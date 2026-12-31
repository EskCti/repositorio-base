//! Casos de uso de apresentação do precificador (orquestram a porta HTTP).

use std::sync::Arc;

use shared_kernel::DomainResult;

use crate::features::ml_pricing::application::ports::IPricingApi;
use crate::features::ml_pricing::domain::{
    DivergenceFilter, DivergenceReport, ImportForm, ImportReport, OfferDetail, OfferFilter,
    OfferPage, OfferPayload, PricingSimulationOut, PricingSimulationPayload,
};

pub struct ListOffersUseCase {
    api: Arc<dyn IPricingApi>,
}

impl ListOffersUseCase {
    pub fn new(api: Arc<dyn IPricingApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, filter: OfferFilter) -> DomainResult<OfferPage> {
        self.api.list_offers(token, filter).await
    }
}

pub struct GetOfferUseCase {
    api: Arc<dyn IPricingApi>,
}

impl GetOfferUseCase {
    pub fn new(api: Arc<dyn IPricingApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, id: &str) -> DomainResult<OfferDetail> {
        self.api.get_offer(token, id).await
    }
}

/// Cria (sem `id`) ou atualiza (com `id`) uma oferta.
pub struct SaveOfferUseCase {
    api: Arc<dyn IPricingApi>,
}

impl SaveOfferUseCase {
    pub fn new(api: Arc<dyn IPricingApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        id: Option<&str>,
        payload: OfferPayload,
    ) -> DomainResult<OfferDetail> {
        match id {
            Some(id) if !id.trim().is_empty() => self.api.update_offer(token, id, payload).await,
            _ => self.api.create_offer(token, payload).await,
        }
    }
}

pub struct DeleteOfferUseCase {
    api: Arc<dyn IPricingApi>,
}

impl DeleteOfferUseCase {
    pub fn new(api: Arc<dyn IPricingApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, id: &str) -> DomainResult<()> {
        self.api.delete_offer(token, id).await
    }
}

pub struct SimulatePricingUseCase {
    api: Arc<dyn IPricingApi>,
}

impl SimulatePricingUseCase {
    pub fn new(api: Arc<dyn IPricingApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        payload: PricingSimulationPayload,
    ) -> DomainResult<PricingSimulationOut> {
        self.api.simulate(token, payload).await
    }
}

pub struct ImportOffersUseCase {
    api: Arc<dyn IPricingApi>,
}

impl ImportOffersUseCase {
    pub fn new(api: Arc<dyn IPricingApi>) -> Self {
        Self { api }
    }

    pub async fn execute(&self, token: &str, form: ImportForm) -> DomainResult<ImportReport> {
        self.api.import(token, form).await
    }
}

pub struct ListDivergencesUseCase {
    api: Arc<dyn IPricingApi>,
}

impl ListDivergencesUseCase {
    pub fn new(api: Arc<dyn IPricingApi>) -> Self {
        Self { api }
    }

    pub async fn execute(
        &self,
        token: &str,
        filter: DivergenceFilter,
    ) -> DomainResult<DivergenceReport> {
        self.api.list_divergences(token, filter).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use shared_kernel::{DomainError, DomainErrors};

    use crate::features::ml_pricing::domain::{
        DivergenceReportItem, ImportRowError, OfferDetail, OfferPage, OfferSummary,
        PricingCalculation, PricingSimulationOut,
    };

    fn sample_detail() -> OfferDetail {
        OfferDetail {
            id: "o-1".into(),
            code: "SKU-001".into(),
            title: "Organizador".into(),
            status: "Active".into(),
            pricing: PricingCalculation {
                you_receive_cents: 12_500,
                profit_cents: 2_500,
                margin_bps: 2_000,
                suggested_price_cents: 12_500,
            },
            ..Default::default()
        }
    }

    fn two_errors() -> DomainErrors {
        DomainErrors::from(vec![
            DomainError::validation("primeiro erro"),
            DomainError::validation("segundo erro"),
        ])
    }

    fn messages(errors: DomainErrors) -> Vec<String> {
        errors
            .into_iter()
            .map(|error| error.message().to_string())
            .collect()
    }

    struct FakePricingApi {
        ok: bool,
        last_id: std::sync::Mutex<Option<String>>,
    }

    impl FakePricingApi {
        fn new(ok: bool) -> Self {
            Self {
                ok,
                last_id: std::sync::Mutex::new(None),
            }
        }
    }

    #[async_trait]
    impl IPricingApi for FakePricingApi {
        async fn list_offers(&self, _token: &str, filter: OfferFilter) -> DomainResult<OfferPage> {
            if self.ok {
                Ok(OfferPage {
                    items: vec![OfferSummary {
                        id: "o-1".into(),
                        code: "SKU-001".into(),
                        title: "Organizador".into(),
                        current_price_cents: 12_500,
                        margin_bps: 2_000,
                        target_margin_bps: 2_000,
                        suggested_price_cents: 12_500,
                        divergence_count: 1,
                        max_severity: Some("Low".into()),
                        status: "Active".into(),
                    }],
                    page: filter.page,
                    per_page: filter.per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }

        async fn get_offer(&self, _token: &str, _id: &str) -> DomainResult<OfferDetail> {
            if self.ok {
                Ok(sample_detail())
            } else {
                Err(two_errors())
            }
        }

        async fn create_offer(
            &self,
            _token: &str,
            payload: OfferPayload,
        ) -> DomainResult<OfferDetail> {
            if self.ok {
                let mut detail = sample_detail();
                detail.code = payload.code;
                Ok(detail)
            } else {
                Err(two_errors())
            }
        }

        async fn update_offer(
            &self,
            _token: &str,
            id: &str,
            payload: OfferPayload,
        ) -> DomainResult<OfferDetail> {
            if self.ok {
                *self.last_id.lock().unwrap() = Some(id.to_string());
                let mut detail = sample_detail();
                detail.id = id.into();
                detail.code = payload.code;
                Ok(detail)
            } else {
                Err(two_errors())
            }
        }

        async fn delete_offer(&self, _token: &str, _id: &str) -> DomainResult<()> {
            if self.ok {
                Ok(())
            } else {
                Err(two_errors())
            }
        }

        async fn simulate(
            &self,
            _token: &str,
            _payload: PricingSimulationPayload,
        ) -> DomainResult<PricingSimulationOut> {
            if self.ok {
                Ok(PricingSimulationOut {
                    you_receive_cents: 12_500,
                    profit_cents: 2_500,
                    margin_bps: 2_000,
                    suggested_price_cents: 12_500,
                    divergences: Vec::new(),
                })
            } else {
                Err(two_errors())
            }
        }

        async fn import(&self, _token: &str, form: ImportForm) -> DomainResult<ImportReport> {
            if self.ok {
                Ok(ImportReport {
                    total_rows: 2,
                    accepted_rows: 1,
                    rejected_rows: 1,
                    errors: vec![ImportRowError {
                        line: 3,
                        field: "ncm".into(),
                        message: form.file_name,
                    }],
                })
            } else {
                Err(two_errors())
            }
        }

        async fn list_divergences(
            &self,
            _token: &str,
            filter: DivergenceFilter,
        ) -> DomainResult<DivergenceReport> {
            if self.ok {
                Ok(DivergenceReport {
                    items: vec![DivergenceReportItem {
                        offer_id: "o-1".into(),
                        code: "SKU-E".into(),
                        title: "Oferta".into(),
                        kind: "Loss".into(),
                        severity: "Critical".into(),
                        message: "loss".into(),
                        ..Default::default()
                    }],
                    page: filter.page,
                    per_page: filter.per_page,
                    total: 1,
                })
            } else {
                Err(two_errors())
            }
        }
    }

    fn api(ok: bool) -> Arc<dyn IPricingApi> {
        Arc::new(FakePricingApi::new(ok))
    }

    #[tokio::test]
    async fn list_get_and_errors_preserve_full_list() {
        let page = ListOffersUseCase::new(api(true))
            .execute("jwt", OfferFilter::new(None, None, None, None, 2, 10))
            .await
            .unwrap();
        assert_eq!(page.page, 2);
        assert_eq!(page.items[0].code, "SKU-001");

        let detail = GetOfferUseCase::new(api(true))
            .execute("jwt", "o-1")
            .await
            .unwrap();
        assert_eq!(detail.pricing.profit_cents, 2_500);

        let errors = ListOffersUseCase::new(api(false))
            .execute("jwt", OfferFilter::default())
            .await
            .unwrap_err();
        assert_eq!(messages(errors), vec!["primeiro erro", "segundo erro"]);
    }

    #[tokio::test]
    async fn save_routes_create_and_update_and_delete() {
        let created = SaveOfferUseCase::new(api(true))
            .execute("jwt", None, OfferPayload::default())
            .await
            .unwrap();
        assert_eq!(created.id, "o-1");

        let update_api = Arc::new(FakePricingApi::new(true));
        let updated = SaveOfferUseCase::new(update_api.clone())
            .execute("jwt", Some("o-9"), OfferPayload::default())
            .await
            .unwrap();
        assert_eq!(updated.id, "o-9");
        assert_eq!(update_api.last_id.lock().unwrap().as_deref(), Some("o-9"));

        DeleteOfferUseCase::new(api(true))
            .execute("jwt", "o-1")
            .await
            .unwrap();
        let errors = DeleteOfferUseCase::new(api(false))
            .execute("jwt", "o-1")
            .await
            .unwrap_err();
        assert_eq!(messages(errors), vec!["primeiro erro", "segundo erro"]);
    }

    #[tokio::test]
    async fn simulate_import_and_divergences() {
        let simulation = SimulatePricingUseCase::new(api(true))
            .execute("jwt", PricingSimulationPayload::default())
            .await
            .unwrap();
        assert_eq!(simulation.margin_bps, 2_000);

        let report = ImportOffersUseCase::new(api(true))
            .execute(
                "jwt",
                ImportForm {
                    file_name: "ofertas.csv".into(),
                    content: "csv".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(report.total_rows, 2);
        assert_eq!(report.errors[0].field, "ncm");

        let divergences = ListDivergencesUseCase::new(api(true))
            .execute(
                "jwt",
                DivergenceFilter::new(Some("Critical".into()), Some("Loss".into()), 1, 20),
            )
            .await
            .unwrap();
        assert_eq!(divergences.items[0].kind_label(), "Prejuízo");

        let errors = ImportOffersUseCase::new(api(false))
            .execute("jwt", ImportForm::default())
            .await
            .unwrap_err();
        assert_eq!(messages(errors), vec!["primeiro erro", "segundo erro"]);
    }
}
