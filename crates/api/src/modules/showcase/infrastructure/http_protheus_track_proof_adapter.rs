use std::time::Duration;

use async_trait::async_trait;
use reqwest::StatusCode;
use serde::Deserialize;
use shared_kernel::DomainResult;
use tracing::Instrument;
use uuid::Uuid;

use crate::modules::showcase::domain::ports::ProtheusTrackProofPort;
use crate::modules::showcase::domain::{
    ProtheusProofContract, ProtheusProofFiscalError, ProtheusProofIdempotency,
    ProtheusProofSnapshot,
};
use crate::telemetry::spans::record_error;
use crate::telemetry::trace_context;

const PROOF_TIMEOUT: Duration = Duration::from_secs(3);

/// Adapter HTTP + ACL da prova viva da trilha Modernização Protheus.
///
/// Cada consulta executa (sem cache) contrato, idempotência e erro fiscal contra
/// o `mock-protheus`. Falhas de transporte/tempo/status/parse viram
/// `ProtheusProofSnapshot::unavailable` (nunca erro 5xx na trilha).
#[derive(Clone)]
pub struct HttpProtheusTrackProofAdapter {
    client: reqwest::Client,
    base_url: String,
}

impl HttpProtheusTrackProofAdapter {
    pub fn new(base_url: impl Into<String>) -> Self {
        let client = reqwest::Client::builder()
            .timeout(PROOF_TIMEOUT)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn request(&self, builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match trace_context::current_trace_context() {
            Some(context) => builder.header("traceparent", context.traceparent()),
            None => builder,
        }
    }

    async fn fetch_proof_inner(&self) -> ProtheusProofSnapshot {
        let contract = match self.fetch_contract().await {
            Ok(contract) => contract,
            Err(error) => return ProtheusProofSnapshot::unavailable(vec![error]),
        };
        let idempotency = match self.check_idempotency().await {
            Ok(idempotency) => idempotency,
            Err(error) => return ProtheusProofSnapshot::unavailable(vec![error]),
        };
        let fiscal = match self.check_fiscal_error().await {
            Ok(fiscal) => fiscal,
            Err(error) => return ProtheusProofSnapshot::unavailable(vec![error]),
        };
        ProtheusProofSnapshot::available(contract, idempotency, fiscal)
    }

    async fn fetch_contract(&self) -> Result<ProtheusProofContract, String> {
        let orders_response = self
            .request(self.client.get(self.url("/mock/protheus/pedidos")))
            .send()
            .await
            .map_err(|error| format!("contract orders request failed: {error}"))?;
        let orders_status = orders_response.status();
        record_upstream_status(orders_status);
        let orders_body = orders_response
            .text()
            .await
            .map_err(|error| format!("contract orders read failed: {error}"))?;

        let customers_response = self
            .request(self.client.get(self.url("/mock/protheus/clientes")))
            .send()
            .await
            .map_err(|error| format!("contract customers request failed: {error}"))?;
        let customers_status = customers_response.status();
        record_upstream_status(customers_status);
        let customers_body = customers_response
            .text()
            .await
            .map_err(|error| format!("contract customers read failed: {error}"))?;

        parse_contract_bodies(
            orders_status,
            &orders_body,
            customers_status,
            &customers_body,
        )
    }

    async fn check_idempotency(&self) -> Result<ProtheusProofIdempotency, String> {
        let key = format!("track-proof-{}", Uuid::new_v4());
        let payload = demo_order_payload();

        let first_response = self
            .request(
                self.client
                    .post(self.url("/mock/protheus/pedidos"))
                    .header("Idempotency-Key", &key)
                    .json(&payload),
            )
            .send()
            .await
            .map_err(|error| format!("idempotency first request failed: {error}"))?;
        let first_status = first_response.status();
        record_upstream_status(first_status);
        let first_body = first_response
            .text()
            .await
            .map_err(|error| format!("idempotency first read failed: {error}"))?;

        let replay_response = self
            .request(
                self.client
                    .post(self.url("/mock/protheus/pedidos"))
                    .header("Idempotency-Key", &key)
                    .json(&payload),
            )
            .send()
            .await
            .map_err(|error| format!("idempotency replay request failed: {error}"))?;
        let replay_status = replay_response.status();
        record_upstream_status(replay_status);
        let replay_header = replay_response
            .headers()
            .get("idempotent-replay")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let replay_body = replay_response
            .text()
            .await
            .map_err(|error| format!("idempotency replay read failed: {error}"))?;

        parse_idempotency_bodies(
            first_status,
            &first_body,
            replay_status,
            replay_header.as_deref(),
            &replay_body,
        )
    }

    async fn check_fiscal_error(&self) -> Result<ProtheusProofFiscalError, String> {
        let response = self
            .request(
                self.client
                    .post(self.url("/mock/protheus/fiscal/validar"))
                    // Não preenche NCM/EAN/CSOSN: dados fiscais vêm da fonte.
                    .json(&serde_json::json!({})),
            )
            .send()
            .await
            .map_err(|error| format!("fiscal request failed: {error}"))?;
        let status = response.status();
        record_upstream_status(status);
        let body = response
            .text()
            .await
            .map_err(|error| format!("fiscal read failed: {error}"))?;
        parse_fiscal_body(status, &body)
    }
}

#[async_trait]
impl ProtheusTrackProofPort for HttpProtheusTrackProofAdapter {
    async fn fetch_proof(&self) -> DomainResult<ProtheusProofSnapshot> {
        let span = tracing::info_span!(
            "protheus_track_proof",
            status = tracing::field::Empty,
            upstream_status = tracing::field::Empty,
            error = tracing::field::Empty
        );
        let snapshot = self.fetch_proof_inner().instrument(span.clone()).await;
        span.record("status", snapshot.status.as_str());
        if snapshot.status == crate::modules::showcase::domain::ProtheusProofStatus::Unavailable {
            record_error(&span, snapshot.errors.join("; "));
        }
        Ok(snapshot)
    }
}

fn record_upstream_status(status: StatusCode) {
    tracing::Span::current().record("upstream_status", status.as_u16());
}

fn demo_order_payload() -> serde_json::Value {
    serde_json::json!({
        "cliente": "000001",
        "loja": "01",
        "itens": [{
            "produto": "PA1001",
            "descricao": "Demo trilha Protheus",
            "quantidade": 1,
            "preco_unitario": 100.0
        }]
    })
}

#[derive(Debug, Deserialize)]
struct OrdersBody {
    pedidos: Vec<OrderRef>,
}

#[derive(Debug, Deserialize)]
struct OrderRef {
    numero: String,
}

#[derive(Debug, Deserialize)]
struct CustomersBody {
    clientes: Vec<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct CreatedOrderBody {
    numero: String,
}

#[derive(Debug, Deserialize)]
struct ErrorsBody {
    errors: Vec<String>,
}

fn parse_contract_bodies(
    orders_status: StatusCode,
    orders_body: &str,
    customers_status: StatusCode,
    customers_body: &str,
) -> Result<ProtheusProofContract, String> {
    if !orders_status.is_success() {
        return Err(format!(
            "contract orders returned unexpected status {}",
            orders_status.as_u16()
        ));
    }
    if !customers_status.is_success() {
        return Err(format!(
            "contract customers returned unexpected status {}",
            customers_status.as_u16()
        ));
    }
    let orders: OrdersBody = serde_json::from_str(orders_body)
        .map_err(|error| format!("contract orders decode failed: {error}"))?;
    let customers: CustomersBody = serde_json::from_str(customers_body)
        .map_err(|error| format!("contract customers decode failed: {error}"))?;
    Ok(ProtheusProofContract {
        orders_status: orders_status.as_u16(),
        orders_count: orders.pedidos.len() as u32,
        customers_status: customers_status.as_u16(),
        customers_count: customers.clientes.len() as u32,
        sample_order: orders
            .pedidos
            .first()
            .map(|order| order.numero.clone())
            .unwrap_or_default(),
    })
}

fn parse_idempotency_bodies(
    first_status: StatusCode,
    first_body: &str,
    replay_status: StatusCode,
    replay_header: Option<&str>,
    replay_body: &str,
) -> Result<ProtheusProofIdempotency, String> {
    if first_status.as_u16() != 201 {
        return Err(format!(
            "idempotency first call returned unexpected status {}",
            first_status.as_u16()
        ));
    }
    if replay_status.as_u16() != 200 {
        return Err(format!(
            "idempotency replay returned unexpected status {}",
            replay_status.as_u16()
        ));
    }
    if replay_header != Some("true") {
        return Err("idempotency replay missing Idempotent-Replay header".to_string());
    }
    let first: CreatedOrderBody = serde_json::from_str(first_body)
        .map_err(|error| format!("idempotency first decode failed: {error}"))?;
    let replay: CreatedOrderBody = serde_json::from_str(replay_body)
        .map_err(|error| format!("idempotency replay decode failed: {error}"))?;
    let same_resource = !first.numero.is_empty() && first.numero == replay.numero;
    if !same_resource {
        return Err("idempotency replay returned a different resource".to_string());
    }
    Ok(ProtheusProofIdempotency {
        first_status: first_status.as_u16(),
        replay_status: replay_status.as_u16(),
        same_resource,
    })
}

fn parse_fiscal_body(status: StatusCode, body: &str) -> Result<ProtheusProofFiscalError, String> {
    if status.as_u16() != 422 {
        return Err(format!(
            "fiscal validation returned unexpected status {}",
            status.as_u16()
        ));
    }
    let parsed: ErrorsBody =
        serde_json::from_str(body).map_err(|error| format!("fiscal decode failed: {error}"))?;
    if parsed.errors.is_empty() {
        return Err("fiscal validation returned no errors".to_string());
    }
    Ok(ProtheusProofFiscalError {
        status: status.as_u16(),
        errors: parsed.errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok() -> StatusCode {
        StatusCode::OK
    }

    #[test]
    fn contract_bodies_map_counts_and_sample_order() {
        let contract = parse_contract_bodies(
            ok(),
            r#"{"pagina":1,"total_paginas":1,"pedidos":[{"numero":"C000001"}]}"#,
            ok(),
            r#"{"pagina":1,"total_paginas":1,"clientes":[{"codigo":"000001"}]}"#,
        )
        .unwrap();
        assert_eq!(contract.orders_status, 200);
        assert_eq!(contract.orders_count, 1);
        assert_eq!(contract.customers_status, 200);
        assert_eq!(contract.customers_count, 1);
        assert_eq!(contract.sample_order, "C000001");

        let empty = parse_contract_bodies(
            ok(),
            r#"{"pagina":1,"total_paginas":1,"pedidos":[]}"#,
            ok(),
            r#"{"pagina":1,"total_paginas":1,"clientes":[]}"#,
        )
        .unwrap();
        assert_eq!(empty.orders_count, 0);
        assert_eq!(empty.sample_order, "");
    }

    #[test]
    fn contract_bodies_reject_non_success_status_and_invalid_json() {
        let errors = parse_contract_bodies(
            StatusCode::SERVICE_UNAVAILABLE,
            r#"{"pedidos":[]}"#,
            ok(),
            r#"{"clientes":[]}"#,
        )
        .unwrap_err();
        assert!(errors.contains("unexpected status 503"));

        let errors = parse_contract_bodies(
            ok(),
            r#"{"pedidos":[]}"#,
            StatusCode::BAD_GATEWAY,
            r#"{"clientes":[]}"#,
        )
        .unwrap_err();
        assert!(errors.contains("unexpected status 502"));

        assert!(parse_contract_bodies(ok(), "bad-json", ok(), r#"{"clientes":[]}"#).is_err());
        assert!(parse_contract_bodies(ok(), r#"{"pedidos":[]}"#, ok(), "bad-json").is_err());
    }

    #[test]
    fn idempotency_bodies_require_created_replay_same_resource_and_header() {
        let result = parse_idempotency_bodies(
            StatusCode::CREATED,
            r#"{"numero":"C000003"}"#,
            ok(),
            Some("true"),
            r#"{"numero":"C000003"}"#,
        )
        .unwrap();
        assert_eq!(result.first_status, 201);
        assert_eq!(result.replay_status, 200);
        assert!(result.same_resource);

        assert!(parse_idempotency_bodies(
            ok(),
            r#"{"numero":"C000003"}"#,
            ok(),
            Some("true"),
            r#"{"numero":"C000003"}"#,
        )
        .unwrap_err()
        .contains("first call"));
        assert!(parse_idempotency_bodies(
            StatusCode::CREATED,
            r#"{"numero":"C000003"}"#,
            StatusCode::CREATED,
            Some("true"),
            r#"{"numero":"C000003"}"#,
        )
        .unwrap_err()
        .contains("replay"));
        assert!(parse_idempotency_bodies(
            StatusCode::CREATED,
            r#"{"numero":"C000003"}"#,
            ok(),
            None,
            r#"{"numero":"C000003"}"#,
        )
        .unwrap_err()
        .contains("Idempotent-Replay"));
        assert!(parse_idempotency_bodies(
            StatusCode::CREATED,
            r#"{"numero":"C000003"}"#,
            ok(),
            Some("true"),
            r#"{"numero":"C000004"}"#,
        )
        .unwrap_err()
        .contains("different resource"));
        assert!(parse_idempotency_bodies(
            StatusCode::CREATED,
            "bad-json",
            ok(),
            Some("true"),
            r#"{"numero":"C000003"}"#,
        )
        .is_err());
        assert!(parse_idempotency_bodies(
            StatusCode::CREATED,
            r#"{"numero":"C000003"}"#,
            ok(),
            Some("true"),
            "bad-json",
        )
        .is_err());
    }

    #[test]
    fn fiscal_body_requires_422_and_errors() {
        let result = parse_fiscal_body(
            StatusCode::UNPROCESSABLE_ENTITY,
            r#"{"errors":["ncm is required","ean is required"]}"#,
        )
        .unwrap();
        assert_eq!(result.status, 422);
        assert_eq!(result.errors.len(), 2);

        assert!(parse_fiscal_body(ok(), r#"{"errors":[]}"#)
            .unwrap_err()
            .contains("unexpected status 200"));
        assert!(
            parse_fiscal_body(StatusCode::UNPROCESSABLE_ENTITY, r#"{"errors":[]}"#)
                .unwrap_err()
                .contains("no errors")
        );
        assert!(parse_fiscal_body(StatusCode::UNPROCESSABLE_ENTITY, "bad-json").is_err());
    }

    #[test]
    fn demo_payload_does_not_invent_fiscal_data() {
        let payload = demo_order_payload();
        assert_eq!(payload["cliente"], "000001");
        assert_eq!(payload["itens"][0]["produto"], "PA1001");
        assert!(payload.get("ncm").is_none());
        assert!(payload.get("ean").is_none());
        assert!(payload.get("csosn").is_none());
    }
}
