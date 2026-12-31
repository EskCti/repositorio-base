use std::sync::Arc;

use chrono::Utc;
use shared_kernel::{DomainError, DomainErrors, DomainResult};

use super::dto::OfferImportReportDTO;
use super::is_offer_conflict;
use crate::modules::ml_pricing::domain::ports::{
    ImportRow, ImportRowError, OfferDraft, OfferImportPort, OfferRepository,
};
use crate::modules::ml_pricing::domain::{
    Offer, OfferId, OfferInput, TaxDataInput, OFFER_CODE_CONFLICT,
};

/// Importa ofertas de CSV com validação acumulada e upsert por `code` (RN-017).
pub struct ImportOffersUseCase {
    repository: Arc<dyn OfferRepository>,
    import_port: Arc<dyn OfferImportPort>,
    max_rows: usize,
}

impl ImportOffersUseCase {
    pub fn new(
        repository: Arc<dyn OfferRepository>,
        import_port: Arc<dyn OfferImportPort>,
        max_rows: usize,
    ) -> Self {
        Self {
            repository,
            import_port,
            max_rows,
        }
    }

    pub async fn execute(&self, bytes: &[u8]) -> DomainResult<OfferImportReportDTO> {
        use tracing::Instrument;

        let span = tracing::info_span!(
            "pricing_import",
            rows = tracing::field::Empty,
            status = tracing::field::Empty,
            error = tracing::field::Empty
        );
        let result = async { self.execute_inner(bytes).await }
            .instrument(span.clone())
            .await;
        match &result {
            Ok(report) => {
                span.record("rows", report.total_rows);
                span.record("status", "ok");
                crate::telemetry::metrics::record_pricing_import_row(
                    "accepted",
                    report.accepted_rows.max(0) as u64,
                );
                crate::telemetry::metrics::record_pricing_import_row(
                    "rejected",
                    report.rejected_rows.max(0) as u64,
                );
            }
            Err(errors) => {
                span.record("status", "error");
                crate::telemetry::spans::record_error(
                    &span,
                    super::message_list(errors).join("; "),
                );
            }
        }
        result
    }

    async fn execute_inner(&self, bytes: &[u8]) -> DomainResult<OfferImportReportDTO> {
        if bytes.is_empty() {
            return Err(DomainErrors::single("import file is empty"));
        }
        let rows = self.import_port.parse_csv(bytes).await?;
        if rows.len() > self.max_rows {
            return Err(DomainErrors::single("import row limit exceeded"));
        }
        let total_rows = rows.len() as i64;
        let mut accepted_rows = 0_i64;
        let mut rejected_rows = 0_i64;
        let mut errors = Vec::new();
        for row in rows {
            let line = row.line;
            let draft = match row.result {
                Ok(draft) => draft,
                Err(row_errors) => {
                    rejected_rows += 1;
                    errors.extend(row_errors);
                    continue;
                }
            };
            match self.apply_row(draft, line).await? {
                Ok(()) => accepted_rows += 1,
                Err(row_errors) => {
                    rejected_rows += 1;
                    errors.extend(row_errors);
                }
            }
        }
        Ok(OfferImportReportDTO::new(
            total_rows,
            accepted_rows,
            rejected_rows,
            errors,
        ))
    }

    async fn apply_row(
        &self,
        draft: OfferDraft,
        line: usize,
    ) -> DomainResult<Result<(), Vec<ImportRowError>>> {
        let input = OfferInput {
            code: draft.code,
            title: draft.title,
            supplier_cost_cents: draft.supplier_cost_cents,
            fee_percent_bps: draft.fee_percent_bps,
            fee_fixed_cents: draft.fee_fixed_cents,
            shipping_cost_cents: draft.shipping_cost_cents,
            current_price_cents: draft.current_price_cents,
            target_margin_bps: draft.target_margin_bps,
            tax_data: TaxDataInput {
                ncm: draft.ncm,
                ean: draft.ean,
                csosn: draft.csosn,
            },
            status: draft.status,
        };
        let now = Utc::now();
        let created = match Offer::create(OfferId::new_v4(), input.clone(), now) {
            Ok(offer) => offer,
            Err(errors) => return Ok(Err(errors_to_row_errors(errors, line))),
        };
        if let Some(mut existing) = self.repository.find_by_code(created.code()).await? {
            if let Err(errors) = existing.update(input, now) {
                return Ok(Err(errors_to_row_errors(errors, line)));
            }
            if let Err(errors) = self.repository.save(&existing).await {
                if is_offer_conflict(&errors) {
                    return Ok(Err(vec![row_error(line, "code", OFFER_CODE_CONFLICT)]));
                }
                return Err(errors);
            }
        } else if let Err(errors) = self.repository.save(&created).await {
            if is_offer_conflict(&errors) {
                return Ok(Err(vec![row_error(line, "code", OFFER_CODE_CONFLICT)]));
            }
            return Err(errors);
        }
        Ok(Ok(()))
    }
}

fn row_error(line: usize, field: &str, message: impl Into<String>) -> ImportRowError {
    ImportRowError {
        line,
        field: field.to_string(),
        message: message.into(),
    }
}

fn field_from_message(message: &str) -> &'static str {
    for field in [
        "code",
        "title",
        "supplier_cost",
        "marketplace_fee_percent",
        "marketplace_fee_fixed",
        "shipping_cost",
        "current_price",
        "target_margin",
        "ncm",
        "ean",
        "csosn",
        "status",
    ] {
        if message.starts_with(field) {
            return field;
        }
    }
    "row"
}

fn errors_to_row_errors(errors: DomainErrors, line: usize) -> Vec<ImportRowError> {
    errors
        .as_slice()
        .iter()
        .map(|error| row_error(line, field_from_message(error.message()), error.message()))
        .collect()
}

/// Cria erros de linha a partir de um `DomainError` avulso (testes/uso interno).
pub fn domain_error_to_row_error(line: usize, error: &DomainError) -> ImportRowError {
    row_error(line, field_from_message(error.message()), error.message())
}

/// Converte linhas de parse em um relatório vazio (helper de testes).
pub fn empty_report(rows: &[ImportRow]) -> OfferImportReportDTO {
    OfferImportReportDTO::new(rows.len() as i64, 0, 0, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_from_message_maps_known_prefixes() {
        assert_eq!(field_from_message("code must not be empty"), "code");
        assert_eq!(
            field_from_message("title must be between 2 and 200 characters"),
            "title"
        );
        assert_eq!(
            field_from_message("marketplace_fee_percent must be between 0 and 10000 basis points"),
            "marketplace_fee_percent"
        );
        assert_eq!(field_from_message("ncm must have exactly 8 digits"), "ncm");
        assert_eq!(field_from_message("something else"), "row");
    }

    #[test]
    fn errors_to_row_errors_keeps_all_errors() {
        let mut errors = DomainErrors::single("ncm must have exactly 8 digits");
        errors.extend(DomainErrors::single("ean must have 8, 12, 13 or 14 digits"));
        errors.extend(DomainErrors::single("csosn must have exactly 3 digits"));
        let mapped = errors_to_row_errors(errors, 4);
        assert_eq!(mapped.len(), 3);
        assert_eq!(mapped[0].line, 4);
        assert_eq!(mapped[0].field, "ncm");
        assert_eq!(mapped[2].field, "csosn");
    }

    #[test]
    fn domain_error_helper_and_empty_report() {
        let error = DomainError::validation("code must not be empty");
        assert_eq!(domain_error_to_row_error(2, &error).field, "code");
        assert_eq!(empty_report(&[]).total_rows, 0);
    }
}
