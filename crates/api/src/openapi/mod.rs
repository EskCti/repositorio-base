//! Agregador OpenAPI/Swagger UI dos BCs do Portfolio Hub (EP-004).

use std::sync::Arc;

use axum::body::Body;
use axum::extract::Path;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};
use utoipa_swagger_ui::Config;

use crate::AppState;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .description(Some("JWT Bearer com claims sub, role e exp (DEC-010)"))
                        .build(),
                ),
            );
        }
    }
}

/// Documento OpenAPI consolidado de Identity, Catalog e Showcase.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Portfolio Hub API",
        version = "0.1.0",
        description = "API REST do Portfolio Hub (Identity, Catalog, Showcase, módulos R1 e enablers)."
    ),
    paths(
        crate::modules::health::health,
        crate::modules::identity::interfaces::http::handlers::register,
        crate::modules::identity::interfaces::http::handlers::login,
        crate::modules::identity::interfaces::http::handlers::logout,
        crate::modules::identity::interfaces::http::handlers::get_profile,
        crate::modules::identity::interfaces::http::handlers::update_profile,
        crate::modules::identity::interfaces::http::handlers::change_password,
        crate::modules::identity::interfaces::http::handlers::list_users,
        crate::modules::identity::interfaces::http::handlers::create_user,
        crate::modules::identity::interfaces::http::handlers::assign_role,
        crate::modules::catalog::interfaces::http::handlers::create_project,
        crate::modules::catalog::interfaces::http::handlers::get_project,
        crate::modules::catalog::interfaces::http::handlers::update_project,
        crate::modules::catalog::interfaces::http::handlers::archive_project,
        crate::modules::catalog::interfaces::http::handlers::create_team,
        crate::modules::catalog::interfaces::http::handlers::get_team,
        crate::modules::catalog::interfaces::http::handlers::update_team,
        crate::modules::catalog::interfaces::http::handlers::add_member,
        crate::modules::catalog::interfaces::http::handlers::remove_member,
        crate::modules::catalog::interfaces::http::handlers::change_member_role,
        crate::modules::catalog::interfaces::http::handlers::create_technology,
        crate::modules::catalog::interfaces::http::handlers::list_technologies,
        crate::modules::catalog::interfaces::http::handlers::link_project_team,
        crate::modules::catalog::interfaces::http::handlers::unlink_project_team,
        crate::modules::catalog::interfaces::http::handlers::link_project_technology,
        crate::modules::catalog::interfaces::http::handlers::unlink_project_technology,
        crate::modules::catalog::interfaces::http::handlers::list_projects,
        crate::modules::catalog::interfaces::http::handlers::get_health_dashboard,
        crate::modules::catalog::interfaces::http::handlers::list_teams,
        crate::modules::showcase::interfaces::http::handlers::list_showcase,
        crate::modules::showcase::interfaces::http::handlers::get_showcase_entry,
        crate::modules::showcase::interfaces::http::handlers::update_showcase_entry,
        crate::modules::showcase::interfaces::http::handlers::get_protheus_track,
        crate::modules::gateway::interfaces::http::handlers::get_protheus_orders,
        crate::modules::gateway::interfaces::http::handlers::get_protheus_customers,
        crate::modules::bulk::interfaces::http::handlers::create_bulk_job,
        crate::modules::bulk::interfaces::http::handlers::list_bulk_jobs,
        crate::modules::bulk::interfaces::http::handlers::get_bulk_job,
        crate::modules::bulk::interfaces::http::handlers::list_bulk_job_errors,
        crate::modules::flags::interfaces::http::handlers::create_flag,
        crate::modules::flags::interfaces::http::handlers::list_flags,
        crate::modules::flags::interfaces::http::handlers::get_flag,
        crate::modules::flags::interfaces::http::handlers::update_flag,
        crate::modules::flags::interfaces::http::handlers::archive_flag,
        crate::modules::flags::interfaces::http::handlers::list_flag_history,
        crate::modules::flags::interfaces::http::handlers::evaluate_flag,
        crate::modules::pdf::interfaces::http::handlers::generate_portfolio_pdf_report,
        crate::modules::pdf::interfaces::http::handlers::generate_custom_pdf_report,
        crate::modules::ml_pricing::interfaces::http::handlers::create_offer,
        crate::modules::ml_pricing::interfaces::http::handlers::list_offers,
        crate::modules::ml_pricing::interfaces::http::handlers::get_offer,
        crate::modules::ml_pricing::interfaces::http::handlers::update_offer,
        crate::modules::ml_pricing::interfaces::http::handlers::delete_offer,
        crate::modules::ml_pricing::interfaces::http::handlers::simulate_pricing,
        crate::modules::ml_pricing::interfaces::http::handlers::import_offers,
        crate::modules::ml_pricing::interfaces::http::handlers::list_divergences
    ),
    components(schemas(
        crate::modules::identity::interfaces::http::error::ErrorResponse,
        crate::modules::identity::application::dto::RegisterInDTO,
        crate::modules::identity::application::dto::LoginInDTO,
        crate::modules::identity::application::dto::UserOutDTO,
        crate::modules::identity::application::dto::AuthTokenOutDTO,
        crate::modules::identity::application::dto::CreateUserInDTO,
        crate::modules::identity::application::dto::AssignRoleInDTO,
        crate::modules::identity::application::dto::UpdateProfileInDTO,
        crate::modules::identity::application::dto::ChangePasswordInDTO,
        crate::modules::identity::application::dto::UserPageOutDTO,
        crate::modules::catalog::application::dto::ProjectInDTO,
        crate::modules::catalog::application::dto::ProjectUpdateInDTO,
        crate::modules::catalog::application::dto::ProjectOutDTO,
        crate::modules::catalog::application::dto::MemberInDTO,
        crate::modules::catalog::application::dto::TeamInDTO,
        crate::modules::catalog::application::dto::TeamUpdateInDTO,
        crate::modules::catalog::application::dto::MemberRoleInDTO,
        crate::modules::catalog::application::dto::MemberOutDTO,
        crate::modules::catalog::application::dto::TeamOutDTO,
        crate::modules::catalog::application::dto::TechnologyInDTO,
        crate::modules::catalog::application::dto::TechnologyOutDTO,
        crate::modules::catalog::application::dto::LinkTeamInDTO,
        crate::modules::catalog::application::dto::LinkTechnologyInDTO,
        crate::modules::catalog::application::dto::ListProjectsParams,
        crate::modules::catalog::application::dto::ProjectSummaryOutDTO,
        crate::modules::catalog::application::dto::ProjectPageOutDTO,
        crate::modules::catalog::application::dto::StatusTotalOutDTO,
        crate::modules::catalog::application::dto::TeamTotalOutDTO,
        crate::modules::catalog::application::dto::TechnologyTotalOutDTO,
        crate::modules::catalog::application::dto::HealthDashboardOutDTO,
        crate::modules::catalog::application::dto::TeamSummaryOutDTO,
        crate::modules::showcase::application::dto::ShowcaseEntryInDTO,
        crate::modules::showcase::application::dto::ShowcaseEntryOutDTO,
        crate::modules::showcase::application::dto::MediaAssetInDTO,
        crate::modules::showcase::application::dto::MediaAssetOutDTO,
        crate::modules::showcase::application::dto::ShowcaseCardDTO,
        crate::modules::showcase::application::dto::ShowcasePageOutDTO,
        crate::modules::showcase::application::dto::ListShowcaseParams,
        crate::modules::showcase::application::protheus_track::ProtheusTrackOutDTO,
        crate::modules::showcase::application::protheus_track::ProtheusTrackStepOutDTO,
        crate::modules::showcase::application::protheus_track::ProtheusProofOutDTO,
        crate::modules::showcase::application::protheus_track::ProtheusProofContractOutDTO,
        crate::modules::showcase::application::protheus_track::ProtheusProofIdempotencyOutDTO,
        crate::modules::showcase::application::protheus_track::ProtheusProofFiscalErrorOutDTO,
        crate::modules::gateway::application::dto::OrderItemOutDTO,
        crate::modules::gateway::application::dto::OrderOutDTO,
        crate::modules::gateway::application::dto::OrdersPageOutDTO,
        crate::modules::gateway::application::dto::CustomerOutDTO,
        crate::modules::gateway::application::dto::CustomersPageOutDTO,
        crate::modules::bulk::application::dto::BulkUploadForm,
        crate::modules::bulk::application::dto::BulkJobOutDTO,
        crate::modules::bulk::application::dto::BulkJobCreatedOutDTO,
        crate::modules::bulk::application::dto::BulkJobPageOutDTO,
        crate::modules::bulk::application::dto::BulkRowErrorOutDTO,
        crate::modules::bulk::application::dto::BulkRowErrorPageOutDTO,
        crate::modules::bulk::application::dto::ListBulkJobsParams,
        crate::modules::bulk::application::dto::ListBulkJobErrorsParams,
        crate::modules::flags::application::dto::CreateFlagInDTO,
        crate::modules::flags::application::dto::UpdateFlagInDTO,
        crate::modules::flags::application::dto::FeatureFlagOutDTO,
        crate::modules::flags::application::dto::FeatureFlagPageOutDTO,
        crate::modules::flags::application::dto::FlagAuditOutDTO,
        crate::modules::flags::application::dto::FlagAuditPageOutDTO,
        crate::modules::flags::application::dto::EvaluateFlagOutDTO,
        crate::modules::flags::application::dto::EvaluateFlagParams,
        crate::modules::flags::application::dto::ListFlagsParams,
        crate::modules::flags::application::dto::ListFlagHistoryParams,
        crate::modules::pdf::application::dto::PortfolioReportParams,
        crate::modules::pdf::application::dto::CustomReportInDTO,
        crate::modules::pdf::application::dto::SectionInDTO,
        crate::modules::pdf::application::dto::TableInDTO,
        crate::modules::ml_pricing::application::dto::TaxDataInDTO,
        crate::modules::ml_pricing::application::dto::TaxDataOutDTO,
        crate::modules::ml_pricing::application::dto::OfferInDTO,
        crate::modules::ml_pricing::application::dto::OfferOutDTO,
        crate::modules::ml_pricing::application::dto::PricingOutDTO,
        crate::modules::ml_pricing::application::dto::DivergenceItemDTO,
        crate::modules::ml_pricing::application::dto::OfferSummaryDTO,
        crate::modules::ml_pricing::application::dto::OfferPageOutDTO,
        crate::modules::ml_pricing::application::dto::PricingSimulationInDTO,
        crate::modules::ml_pricing::application::dto::PricingSimulationOutDTO,
        crate::modules::ml_pricing::application::dto::ImportRowErrorDTO,
        crate::modules::ml_pricing::application::dto::OfferImportReportDTO,
        crate::modules::ml_pricing::application::dto::DivergenceOutDTO,
        crate::modules::ml_pricing::application::dto::DivergenceReportDTO,
        crate::modules::ml_pricing::application::dto::ListOffersParams,
        crate::modules::ml_pricing::application::dto::ListDivergencesParams,
        crate::modules::ml_pricing::application::dto::PricingImportForm
    )),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

/// Rotas públicas de documentação: Swagger UI em `/docs` e JSON OpenAPI.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api-docs/openapi.json", get(openapi_json))
        .route("/docs", get(docs_index))
        .route("/docs/", get(docs_index))
        .route("/docs/{*rest}", get(docs_asset))
}

async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

fn swagger_config() -> Arc<Config<'static>> {
    Arc::new(Config::new(["/api-docs/openapi.json"]))
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "documentation asset not found").into_response()
}

fn asset_not_found() -> Response {
    not_found()
}

fn swagger_error(error: Box<dyn std::error::Error>) -> Response {
    tracing::error!(%error, "swagger ui serve error");
    (StatusCode::INTERNAL_SERVER_ERROR, "documentation error").into_response()
}

fn serve_swagger(path: &str, rewrite_relative: bool) -> Response {
    match utoipa_swagger_ui::serve(path, swagger_config()) {
        Ok(Some(file)) => {
            let bytes = if rewrite_relative {
                String::from_utf8_lossy(&file.bytes)
                    .replace("\"./", "\"/docs/")
                    .into_bytes()
            } else {
                file.bytes.into_owned()
            };
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, file.content_type)
                .body(Body::from(bytes))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
        }
        Ok(None) => asset_not_found(),
        Err(error) => swagger_error(error),
    }
}

async fn docs_index() -> Response {
    serve_swagger("index.html", true)
}

async fn docs_asset(Path(rest): Path<String>) -> Response {
    serve_swagger(&rest, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_doc_contains_cross_bc_paths_and_bearer_security() {
        let doc = ApiDoc::openapi();
        let json = serde_json::to_value(&doc).expect("serialize openapi");
        let paths = json["paths"].as_object().expect("paths object");

        for expected in [
            "/health",
            "/api/auth/login",
            "/api/me",
            "/api/users",
            "/api/projects",
            "/api/projects/{id}",
            "/api/teams",
            "/api/technologies",
            "/api/health-dashboard",
            "/api/showcase",
            "/api/showcase/{idea}",
            "/api/protheus-track",
            "/api/bulk/jobs",
            "/api/bulk/jobs/{id}",
            "/api/bulk/jobs/{id}/errors",
            "/api/flags",
            "/api/flags/{id}",
            "/api/flags/{id}/archive",
            "/api/flags/{id}/history",
            "/api/flags/evaluate/{environment}/{key}",
            "/api/pdf/reports/portfolio",
            "/api/pdf/reports/custom",
            "/api/pricing/offers",
            "/api/pricing/offers/{id}",
            "/api/pricing/simulate",
            "/api/pricing/import",
            "/api/pricing/divergences",
        ] {
            assert!(paths.contains_key(expected), "missing path {expected}");
        }

        let schemes = json["components"]["securitySchemes"]
            .as_object()
            .expect("security schemes");
        assert_eq!(schemes["bearer_auth"]["scheme"], "bearer");
        assert_eq!(schemes["bearer_auth"]["bearerFormat"], "JWT");

        let protected = &paths["/api/projects"]["post"]["security"];
        assert!(protected
            .as_array()
            .expect("security array")
            .iter()
            .any(|entry| entry.get("bearer_auth").is_some()));

        for path in [
            "/api/bulk/jobs",
            "/api/bulk/jobs/{id}",
            "/api/bulk/jobs/{id}/errors",
            "/api/flags",
            "/api/flags/{id}",
            "/api/flags/{id}/archive",
            "/api/flags/{id}/history",
            "/api/flags/evaluate/{environment}/{key}",
            "/api/pdf/reports/portfolio",
            "/api/pdf/reports/custom",
            "/api/pricing/offers",
            "/api/pricing/offers/{id}",
            "/api/pricing/simulate",
            "/api/pricing/import",
            "/api/pricing/divergences",
        ] {
            let methods = paths[path].as_object().expect("secured path object");
            for operation in methods.values() {
                let security = operation["security"].as_array().expect("security array");
                assert!(security
                    .iter()
                    .any(|entry| entry.get("bearer_auth").is_some()));
            }
        }
        let upload = &paths["/api/bulk/jobs"]["post"];
        let media = &upload["requestBody"]["content"]["multipart/form-data"];
        assert_eq!(media["schema"]["type"], "object");
        assert_eq!(media["schema"]["properties"]["file"]["type"], "string");
        assert_eq!(media["schema"]["properties"]["file"]["format"], "binary");
        assert_eq!(media["schema"]["required"][0], "file");
        assert!(json["components"]["schemas"]["BulkJobOutDTO"].is_object());
        assert!(json["components"]["schemas"]["BulkJobCreatedOutDTO"].is_object());
        assert!(json["components"]["schemas"]["BulkRowErrorPageOutDTO"].is_object());

        for schema in [
            "CreateFlagInDTO",
            "UpdateFlagInDTO",
            "FeatureFlagOutDTO",
            "FeatureFlagPageOutDTO",
            "FlagAuditOutDTO",
            "FlagAuditPageOutDTO",
            "EvaluateFlagOutDTO",
            "ListFlagsParams",
            "ListFlagHistoryParams",
        ] {
            assert!(
                json["components"]["schemas"][schema].is_object(),
                "missing schema {schema}"
            );
        }
        assert_eq!(
            paths["/api/flags"]["post"]["requestBody"]["content"]["application/json"]["schema"]
                ["$ref"],
            "#/components/schemas/CreateFlagInDTO"
        );
        assert_eq!(
            paths["/api/flags/{id}"]["put"]["requestBody"]["content"]["application/json"]["schema"]
                ["$ref"],
            "#/components/schemas/UpdateFlagInDTO"
        );
        for schema in [
            "OfferInDTO",
            "OfferOutDTO",
            "OfferSummaryDTO",
            "OfferPageOutDTO",
            "PricingSimulationInDTO",
            "PricingSimulationOutDTO",
            "OfferImportReportDTO",
            "ImportRowErrorDTO",
            "DivergenceOutDTO",
            "DivergenceReportDTO",
            "ListOffersParams",
            "ListDivergencesParams",
            "PricingImportForm",
        ] {
            assert!(
                json["components"]["schemas"][schema].is_object(),
                "missing schema {schema}"
            );
        }
        let pricing_upload = &paths["/api/pricing/import"]["post"];
        let pricing_media = &pricing_upload["requestBody"]["content"]["multipart/form-data"];
        assert_eq!(
            pricing_media["schema"]["properties"]["file"]["format"],
            "binary"
        );
        let pricing_tag = &paths["/api/pricing/offers"]["post"]["tags"];
        assert!(pricing_tag
            .as_array()
            .expect("tags")
            .iter()
            .any(|tag| tag == "ml-pricing"));
        for schema in [
            "PortfolioReportParams",
            "CustomReportInDTO",
            "SectionInDTO",
            "TableInDTO",
        ] {
            assert!(
                json["components"]["schemas"][schema].is_object(),
                "missing schema {schema}"
            );
        }
        for path in ["/api/pdf/reports/portfolio", "/api/pdf/reports/custom"] {
            let method = if path.ends_with("portfolio") {
                &paths[path]["get"]
            } else {
                &paths[path]["post"]
            };
            assert!(
                method["responses"]["200"]["content"]["application/pdf"].is_object(),
                "missing application/pdf response for {path}"
            );
        }
    }

    #[test]
    fn api_doc_lists_showcase_public_and_identity_public() {
        let json = serde_json::to_value(ApiDoc::openapi()).expect("serialize openapi");
        assert!(json["paths"]["/api/showcase"]["get"].is_object());
        assert!(json["paths"]["/api/auth/register"]["post"].is_object());
        assert!(json["paths"]["/api/protheus-track"]["get"].is_object());
        assert!(json["paths"]["/api/protheus-track"]["get"]
            .get("security")
            .is_none());
        assert!(json["components"]["schemas"]["ShowcaseEntryOutDTO"].is_object());
        assert!(json["components"]["schemas"]["UserOutDTO"].is_object());
        assert!(json["components"]["schemas"]["ProjectOutDTO"].is_object());
        for schema in [
            "ProtheusTrackOutDTO",
            "ProtheusTrackStepOutDTO",
            "ProtheusProofOutDTO",
            "ProtheusProofContractOutDTO",
            "ProtheusProofIdempotencyOutDTO",
            "ProtheusProofFiscalErrorOutDTO",
        ] {
            assert!(
                json["components"]["schemas"][schema].is_object(),
                "missing schema {schema}"
            );
        }
        let showcase_schema = &json["components"]["schemas"]["ShowcaseEntryOutDTO"];
        assert!(showcase_schema["properties"]["track"].is_object());
        let params = json["paths"]["/api/showcase"]["get"]["parameters"]
            .as_array()
            .expect("showcase params");
        assert!(params.iter().any(|param| param["name"] == "track"));
    }
    async fn response_body(response: Response) -> (StatusCode, String) {
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn docs_handlers_serve_index_assets_and_json() {
        let (status, html) = response_body(docs_index().await).await;
        assert_eq!(status, StatusCode::OK);
        assert!(html.contains("swagger"));
        assert!(html.contains("/docs/"));

        let (status, initializer) =
            response_body(docs_asset(Path("swagger-initializer.js".into())).await).await;
        assert_eq!(status, StatusCode::OK);
        assert!(initializer.contains("/api-docs/openapi.json"));

        let (status, missing) =
            response_body(docs_asset(Path("missing-asset.js".into())).await).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(missing.contains("not found"));

        let (status, json) = response_body(openapi_json().await.into_response()).await;
        assert_eq!(status, StatusCode::OK);
        assert!(json.contains("\"/api/showcase\""));
    }
}
