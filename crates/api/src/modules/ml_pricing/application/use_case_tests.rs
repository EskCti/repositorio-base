use std::sync::Arc;

use shared_kernel::DomainErrors;

use super::dto::{ListDivergencesParams, ListOffersParams, PricingSimulationInDTO, TaxDataInDTO};
use super::test_support::{
    offer_detail, offer_from_input, sample_offer, sample_offer_dto, sample_offer_input,
    sample_offer_with_tax, FakeOfferImportPort, FakeOfferReadRepository, FakeOfferRepository,
};
use super::{
    is_offer_conflict, is_offer_not_found, CreateOfferUseCase, DeleteOfferUseCase, GetOfferQuery,
    ImportOffersUseCase, ListDivergencesQuery, ListOffersQuery, SimulatePricingUseCase,
    UpdateOfferUseCase,
};
use crate::modules::ml_pricing::domain::ports::{
    DivergenceView, ImportRow, ImportRowError, OfferDraft, OfferFilter, OfferSummary, Page,
    PageQuery,
};
use crate::modules::ml_pricing::domain::{
    DivergenceKind, DivergenceSeverity, OfferCode, OfferId, OfferStatus, ProductTitle,
};

fn repo() -> Arc<FakeOfferRepository> {
    Arc::new(FakeOfferRepository::new())
}

fn simulation_input(
    supplier_cost_cents: i64,
    fee_percent_bps: i64,
    fee_fixed_cents: i64,
    shipping_cost_cents: i64,
    current_price_cents: i64,
    target_margin_bps: i64,
) -> PricingSimulationInDTO {
    PricingSimulationInDTO {
        supplier_cost_cents,
        fee_percent_bps,
        fee_fixed_cents,
        shipping_cost_cents,
        current_price_cents,
        target_margin_bps,
        tax_data: None,
    }
}

#[tokio::test]
async fn create_offer_success_normalizes_code_and_computes_pricing() {
    let repository = repo();
    let output = CreateOfferUseCase::new(repository.clone())
        .execute(sample_offer_dto())
        .await
        .unwrap();
    assert_eq!(output.code, "SKU-001");
    assert_eq!(output.status, "Active");
    assert_eq!(output.pricing.you_receive_cents, 12_500);
    assert_eq!(output.pricing.profit_cents, 2_500);
    assert_eq!(output.pricing.margin_bps, 2_000);
    assert_eq!(output.pricing.suggested_price_cents, 12_500);
    assert!(output.tax_data.ncm.is_none());
    assert_eq!(output.divergences.len(), 1);
    assert_eq!(output.divergences[0].kind, "MissingTaxData");
    assert_eq!(repository.count(), 1);
}

#[tokio::test]
async fn create_offer_rejects_duplicate_code_with_conflict() {
    let repository = repo();
    repository.seed(sample_offer());
    let mut input = sample_offer_dto();
    input.code = " sku-001 ".into();
    let errors = CreateOfferUseCase::new(repository.clone())
        .execute(input)
        .await
        .unwrap_err();
    assert!(is_offer_conflict(&errors));
    assert_eq!(repository.count(), 1);
}

#[tokio::test]
async fn create_offer_accumulates_scenario_h_errors_without_persisting() {
    let repository = repo();
    let mut input = sample_offer_dto();
    input.tax_data = Some(TaxDataInDTO {
        ncm: Some("123".into()),
        ean: Some("123".into()),
        csosn: Some("12".into()),
    });
    let errors = CreateOfferUseCase::new(repository.clone())
        .execute(input)
        .await
        .unwrap_err();
    assert_eq!(errors.as_slice().len(), 3);
    assert_eq!(repository.count(), 0);
}

#[tokio::test]
async fn update_offer_updates_fields_and_detects_conflict_and_not_found() {
    let repository = repo();
    let offer = sample_offer();
    let id = *offer.id();
    repository.seed(offer);
    let mut input = sample_offer_dto();
    input.title = "Novo título".into();
    input.current_price_cents = 15_000;
    input.status = Some("Inactive".into());
    let output = UpdateOfferUseCase::new(repository.clone())
        .execute(id, input.clone())
        .await
        .unwrap();
    assert_eq!(output.title, "Novo título");
    assert_eq!(output.status, "Inactive");
    assert_eq!(output.pricing.profit_cents, 5_000);

    let missing_id = OfferId::new_v4();
    let errors = UpdateOfferUseCase::new(repository.clone())
        .execute(missing_id, sample_offer_dto())
        .await
        .unwrap_err();
    assert!(is_offer_not_found(&errors));

    let other = sample_offer_input();
    let mut other_input = other.clone();
    other_input.code = "SKU-002".into();
    repository.seed(offer_from_input(other_input));
    let mut conflicting = sample_offer_dto();
    conflicting.code = "SKU-002".into();
    let errors = UpdateOfferUseCase::new(repository.clone())
        .execute(id, conflicting)
        .await
        .unwrap_err();
    assert!(is_offer_conflict(&errors));
}

#[tokio::test]
async fn delete_offer_removes_existing_and_returns_not_found() {
    let repository = repo();
    let offer = sample_offer();
    let id = *offer.id();
    repository.seed(offer);
    DeleteOfferUseCase::new(repository.clone())
        .execute(id)
        .await
        .unwrap();
    assert_eq!(repository.count(), 0);
    let errors = DeleteOfferUseCase::new(repository.clone())
        .execute(id)
        .await
        .unwrap_err();
    assert!(is_offer_not_found(&errors));
}

#[test]
fn simulate_pricing_covers_scenarios_a_to_f() {
    let cases = [
        (
            simulation_input(10_000, 0, 0, 0, 12_500, 2_000),
            (12_500, 2_500, 2_000, 12_500),
        ),
        (
            simulation_input(10_000, 1_200, 0, 2_000, 20_000, 2_000),
            (15_600, 5_600, 2_800, 17_647),
        ),
        (
            simulation_input(5_000, 0, 400, 1_000, 7_111, 1_000),
            (5_711, 711, 1_000, 7_111),
        ),
        (
            simulation_input(10_000, 1_000, 0, 2_000, 13_000, 2_000),
            (9_700, -300, -231, 17_143),
        ),
        (
            simulation_input(10_000, 1_000, 0, 0, 14_000, 2_000),
            (12_600, 2_600, 1_857, 14_286),
        ),
    ];
    for (input, expected) in cases {
        let output = SimulatePricingUseCase::new().execute(input).unwrap();
        assert_eq!(
            (
                output.you_receive_cents,
                output.profit_cents,
                output.margin_bps,
                output.suggested_price_cents
            ),
            expected
        );
    }
}

#[test]
fn simulate_pricing_rejects_scenario_d_and_accumulates_validation_errors() {
    let errors = SimulatePricingUseCase::new()
        .execute(simulation_input(10_000, 6_000, 0, 0, 13_000, 4_000))
        .unwrap_err();
    assert!(errors
        .as_slice()
        .iter()
        .any(|error| error.message().contains("unviable")));

    let errors = SimulatePricingUseCase::new()
        .execute(PricingSimulationInDTO {
            supplier_cost_cents: -1,
            fee_percent_bps: 10_001,
            fee_fixed_cents: -1,
            shipping_cost_cents: -1,
            current_price_cents: 0,
            target_margin_bps: 10_001,
            tax_data: Some(TaxDataInDTO {
                ncm: Some("123".into()),
                ean: Some("123".into()),
                csosn: Some("12".into()),
            }),
        })
        .unwrap_err();
    assert!(errors.as_slice().len() >= 8);
}

#[tokio::test]
async fn get_offer_query_returns_detail_and_not_found() {
    let read_repo = Arc::new(FakeOfferReadRepository::new());
    let offer = sample_offer_with_tax();
    let id = *offer.id();
    read_repo.insert_detail(offer_detail(&offer));
    let output = GetOfferQuery::new(read_repo.clone())
        .execute(id)
        .await
        .unwrap();
    assert_eq!(output.code, "SKU-001");
    assert!(output.divergences.is_empty());

    let errors = GetOfferQuery::new(read_repo)
        .execute(OfferId::new_v4())
        .await
        .unwrap_err();
    assert!(is_offer_not_found(&errors));
}

#[tokio::test]
async fn list_offers_query_validates_and_maps_page() {
    let read_repo = Arc::new(FakeOfferReadRepository::new());
    let offer = sample_offer();
    read_repo.set_summaries(Page {
        items: vec![OfferSummary {
            id: *offer.id(),
            code: offer.code().clone(),
            title: offer.title().clone(),
            current_price_cents: 12_500,
            margin_bps: 2_000,
            target_margin_bps: 2_000,
            suggested_price_cents: 12_500,
            divergence_count: 1,
            max_severity: Some(DivergenceSeverity::Low),
            status: offer.status(),
        }],
        page: 2,
        per_page: 10,
        total: 11,
    });
    let output = ListOffersQuery::new(read_repo.clone())
        .execute(ListOffersParams {
            code: Some(" sku ".into()),
            title: Some(" gaveta ".into()),
            status: Some("Active".into()),
            severity: Some("Low".into()),
            page: Some(2),
            per_page: Some(10),
        })
        .await
        .unwrap();
    assert_eq!(output.total, 11);
    assert_eq!(output.items.len(), 1);
    assert_eq!(output.items[0].code, "SKU-001");
    assert_eq!(output.items[0].max_severity.as_deref(), Some("Low"));
    let filter = read_repo.last_filter.lock().unwrap().clone().unwrap();
    assert_eq!(filter.code.as_deref(), Some("sku"));
    assert_eq!(filter.title.as_deref(), Some("gaveta"));
    assert_eq!(filter.status, Some(OfferStatus::Active));
    assert_eq!(filter.severity, Some(DivergenceSeverity::Low));
    assert_eq!(
        *read_repo.last_page.lock().unwrap(),
        Some(PageQuery {
            page: 2,
            per_page: 10
        })
    );
    assert_eq!(
        filter,
        OfferFilter {
            code: Some("sku".into()),
            title: Some("gaveta".into()),
            status: Some(OfferStatus::Active),
            severity: Some(DivergenceSeverity::Low),
        }
    );

    let errors = ListOffersQuery::new(read_repo.clone())
        .execute(ListOffersParams {
            status: Some("unknown".into()),
            severity: Some("unknown".into()),
            page: Some(0),
            per_page: Some(101),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_eq!(errors.as_slice().len(), 4);

    let empty = ListOffersQuery::new(Arc::new(FakeOfferReadRepository::new()))
        .execute(ListOffersParams::default())
        .await
        .unwrap();
    assert_eq!(empty.total, 0);
    assert!(empty.items.is_empty());
}

#[tokio::test]
async fn list_divergences_query_validates_filters_and_maps_page() {
    let read_repo = Arc::new(FakeOfferReadRepository::new());
    let offer = sample_offer();
    read_repo.set_divergences(Page {
        items: vec![DivergenceView {
            offer_id: *offer.id(),
            code: offer.code().clone(),
            title: offer.title().clone(),
            kind: DivergenceKind::MissingTaxData,
            severity: DivergenceSeverity::Low,
            message: "tax data is missing".into(),
            current_price_cents: 12_500,
            suggested_price_cents: 12_500,
            current_margin_bps: 2_000,
            target_margin_bps: 2_000,
        }],
        page: 1,
        per_page: 20,
        total: 1,
    });
    let output = ListDivergencesQuery::new(read_repo.clone())
        .execute(ListDivergencesParams {
            severity: Some("Low".into()),
            kind: Some("MissingTaxData".into()),
            page: Some(1),
            per_page: Some(20),
        })
        .await
        .unwrap();
    assert_eq!(output.total, 1);
    assert_eq!(output.items[0].kind, "MissingTaxData");
    assert_eq!(output.items[0].severity, "Low");
    assert_eq!(
        *read_repo.last_divergence_filter.lock().unwrap(),
        Some(
            crate::modules::ml_pricing::domain::ports::DivergenceFilter {
                severity: Some(DivergenceSeverity::Low),
                kind: Some(DivergenceKind::MissingTaxData),
            }
        )
    );

    let errors = ListDivergencesQuery::new(read_repo)
        .execute(ListDivergencesParams {
            severity: Some("bad".into()),
            kind: Some("bad".into()),
            page: Some(0),
            per_page: Some(0),
        })
        .await
        .unwrap_err();
    assert_eq!(errors.as_slice().len(), 4);
}

fn draft_for(code: &str) -> OfferDraft {
    OfferDraft {
        code: code.into(),
        title: "Oferta importada".into(),
        supplier_cost_cents: 10_000,
        fee_percent_bps: 0,
        fee_fixed_cents: 0,
        shipping_cost_cents: 0,
        current_price_cents: 12_500,
        target_margin_bps: 2_000,
        ncm: None,
        ean: None,
        csosn: None,
        status: None,
    }
}

#[tokio::test]
async fn import_offers_accepts_valid_rows_upserts_by_code_and_reports_errors() {
    let repository = repo();
    let existing = sample_offer();
    let existing_id = *existing.id();
    repository.seed(existing);
    let invalid_draft = OfferDraft {
        code: "SKU-003".into(),
        title: "Kit Cabos USB-C 3un".into(),
        supplier_cost_cents: 0,
        fee_percent_bps: 1_000,
        fee_fixed_cents: 0,
        shipping_cost_cents: 0,
        current_price_cents: 10_000,
        target_margin_bps: 2_000,
        ncm: Some("123".into()),
        ean: Some("123".into()),
        csosn: Some("12".into()),
        status: None,
    };
    let rows = vec![
        ImportRow {
            line: 2,
            result: Ok(draft_for(" sku-001 ")),
        },
        ImportRow {
            line: 3,
            result: Err(vec![ImportRowError {
                line: 3,
                field: "supplier_cost".into(),
                message: "supplier_cost must be a valid number".into(),
            }]),
        },
        ImportRow {
            line: 4,
            result: Ok(invalid_draft),
        },
        ImportRow {
            line: 5,
            result: Ok(draft_for("SKU-004")),
        },
    ];
    let port = Arc::new(FakeOfferImportPort::with_rows(rows));
    let report = ImportOffersUseCase::new(repository.clone(), port.clone(), 10)
        .execute(b"csv")
        .await
        .unwrap();
    assert_eq!(report.total_rows, 4);
    assert_eq!(report.accepted_rows, 2);
    assert_eq!(report.rejected_rows, 2);
    assert_eq!(report.errors.len(), 4);
    assert_eq!(report.errors[0].line, 3);
    assert_eq!(report.errors[0].field, "supplier_cost");
    let fiscal_fields = report
        .errors
        .iter()
        .filter(|error| error.line == 4)
        .map(|error| error.field.as_str())
        .collect::<Vec<_>>();
    assert_eq!(fiscal_fields, vec!["ncm", "ean", "csosn"]);
    assert_eq!(port.calls(), 1);
    assert_eq!(repository.count(), 2);
    let updated = repository.get(&existing_id).unwrap();
    assert_eq!(updated.title().as_str(), "Oferta importada");
    assert_eq!(updated.code().as_str(), "SKU-001");
    assert_eq!(updated.status(), OfferStatus::Active);
    let created = repository.find_by_code_value("SKU-004").unwrap();
    assert!(created.tax_data().ncm().is_none());
    assert_eq!(created.title().as_str(), "Oferta importada");
}

#[tokio::test]
async fn import_offers_validates_empty_file_header_rows_limit_and_port_error() {
    let repository = repo();
    let port = Arc::new(FakeOfferImportPort::with_rows(vec![]));
    let use_case = ImportOffersUseCase::new(repository.clone(), port.clone(), 1);
    let errors = use_case.execute(b"").await.unwrap_err();
    assert_eq!(errors.as_slice()[0].message(), "import file is empty");
    assert_eq!(port.calls(), 0);

    let port = Arc::new(FakeOfferImportPort::with_error(DomainErrors::single(
        "invalid import header",
    )));
    let errors = ImportOffersUseCase::new(repository.clone(), port, 10)
        .execute(b"csv")
        .await
        .unwrap_err();
    assert_eq!(errors.as_slice()[0].message(), "invalid import header");

    let port = Arc::new(FakeOfferImportPort::with_rows(vec![
        ImportRow {
            line: 2,
            result: Ok(draft_for("SKU-001")),
        },
        ImportRow {
            line: 3,
            result: Ok(draft_for("SKU-002")),
        },
    ]));
    let errors = ImportOffersUseCase::new(repository.clone(), port, 1)
        .execute(b"csv")
        .await
        .unwrap_err();
    assert_eq!(errors.as_slice()[0].message(), "import row limit exceeded");
    assert_eq!(repository.count(), 0);
}

#[test]
fn sample_offer_helpers_build_expected_domain_values() {
    let offer = sample_offer_with_tax();
    assert_eq!(offer.code(), &OfferCode::try_new("SKU-001").unwrap());
    assert_eq!(
        offer.title(),
        &ProductTitle::try_new("Organizador de Gaveta 4 Divisões").unwrap()
    );
    assert_eq!(offer.status(), OfferStatus::Active);
}
