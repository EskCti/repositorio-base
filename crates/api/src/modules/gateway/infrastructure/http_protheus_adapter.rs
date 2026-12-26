use async_trait::async_trait;
use serde::Deserialize;
use shared_kernel::{DomainErrors, DomainResult};

use crate::modules::gateway::domain::ports::ProtheusGatewayPort;
use crate::modules::gateway::domain::{Customer, CustomersPage, Order, OrderItem, OrdersPage};
use crate::telemetry::trace_context;

/// Adapter HTTP + ACL do Protheus mock (`/mock/protheus/*`).
#[derive(Clone)]
pub struct HttpProtheusAdapter {
    client: reqwest::Client,
    base_url: String,
}

impl HttpProtheusAdapter {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn request(&self, path: &str) -> reqwest::RequestBuilder {
        let builder = self.client.get(self.url(path));
        match trace_context::current_trace_context() {
            Some(context) => builder.header("traceparent", context.traceparent()),
            None => builder,
        }
    }

    fn record_upstream_status(response: &reqwest::Response) {
        tracing::Span::current().record("upstream_status", response.status().as_u16());
    }
}

#[derive(Debug, Deserialize)]
struct ExternalOrderItem {
    produto: String,
    descricao: String,
    quantidade: u32,
    preco_unitario: f64,
}

#[derive(Debug, Deserialize)]
struct ExternalOrder {
    numero: String,
    filial: String,
    cliente: String,
    loja: String,
    data_emissao: String,
    valor_total: f64,
    status: String,
    itens: Vec<ExternalOrderItem>,
}

#[derive(Debug, Deserialize)]
struct ExternalOrdersPage {
    pagina: u32,
    total_paginas: u32,
    pedidos: Vec<ExternalOrder>,
}

#[derive(Debug, Deserialize)]
struct ExternalCustomer {
    codigo: String,
    loja: String,
    nome: String,
    cnpj: String,
    cidade: String,
    uf: String,
    status: String,
}

#[derive(Debug, Deserialize)]
struct ExternalCustomersPage {
    pagina: u32,
    total_paginas: u32,
    clientes: Vec<ExternalCustomer>,
}

fn map_orders(payload: ExternalOrdersPage) -> OrdersPage {
    OrdersPage {
        page: payload.pagina,
        total_pages: payload.total_paginas,
        orders: payload
            .pedidos
            .into_iter()
            .map(|order| Order {
                number: order.numero,
                branch: order.filial,
                customer_code: order.cliente,
                store: order.loja,
                issue_date: order.data_emissao,
                total_value: order.valor_total,
                status: order.status,
                items: order
                    .itens
                    .into_iter()
                    .map(|item| OrderItem {
                        product_code: item.produto,
                        description: item.descricao,
                        quantity: item.quantidade,
                        unit_price: item.preco_unitario,
                    })
                    .collect(),
            })
            .collect(),
    }
}

fn map_customers(payload: ExternalCustomersPage) -> CustomersPage {
    CustomersPage {
        page: payload.pagina,
        total_pages: payload.total_paginas,
        customers: payload
            .clientes
            .into_iter()
            .map(|customer| Customer {
                code: customer.codigo,
                store: customer.loja,
                name: customer.nome,
                tax_id: customer.cnpj,
                city: customer.cidade,
                state: customer.uf,
                status: customer.status,
            })
            .collect(),
    }
}

fn upstream_error(context: &'static str, detail: impl std::fmt::Display) -> DomainErrors {
    tracing::error!(%detail, context, "gateway upstream error");
    DomainErrors::single("upstream unavailable")
}

#[async_trait]
impl ProtheusGatewayPort for HttpProtheusAdapter {
    async fn fetch_orders(&self) -> DomainResult<OrdersPage> {
        let response = self
            .request("/mock/protheus/pedidos")
            .send()
            .await
            .map_err(|error| upstream_error("orders request", error))?;
        Self::record_upstream_status(&response);
        if !response.status().is_success() {
            return Err(upstream_error("orders status", response.status()));
        }
        let payload = response
            .json::<ExternalOrdersPage>()
            .await
            .map_err(|error| upstream_error("orders decode", error))?;
        Ok(map_orders(payload))
    }

    async fn fetch_customers(&self) -> DomainResult<CustomersPage> {
        let response = self
            .request("/mock/protheus/clientes")
            .send()
            .await
            .map_err(|error| upstream_error("customers request", error))?;
        Self::record_upstream_status(&response);
        if !response.status().is_success() {
            return Err(upstream_error("customers status", response.status()));
        }
        let payload = response
            .json::<ExternalCustomersPage>()
            .await
            .map_err(|error| upstream_error("customers decode", error))?;
        Ok(map_customers(payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acl_maps_orders_payload_to_internal_contract() {
        let payload: ExternalOrdersPage = serde_json::from_str(
            r#"{
                "pagina": 1,
                "total_paginas": 2,
                "pedidos": [{
                    "numero": "C000001",
                    "filial": "01",
                    "cliente": "000001",
                    "loja": "01",
                    "data_emissao": "2026-12-01",
                    "valor_total": 15400.50,
                    "status": "Aprovado",
                    "itens": [{
                        "produto": "PA1001",
                        "descricao": "Plano",
                        "quantidade": 10,
                        "preco_unitario": 1540.05
                    }]
                }]
            }"#,
        )
        .expect("external orders");
        let page = map_orders(payload);
        assert_eq!(page.page, 1);
        assert_eq!(page.total_pages, 2);
        assert_eq!(page.orders[0].number, "C000001");
        assert_eq!(page.orders[0].branch, "01");
        assert_eq!(page.orders[0].customer_code, "000001");
        assert_eq!(page.orders[0].store, "01");
        assert_eq!(page.orders[0].issue_date, "2026-12-01");
        assert_eq!(page.orders[0].total_value, 15400.50);
        assert_eq!(page.orders[0].status, "Aprovado");
        assert_eq!(page.orders[0].items[0].product_code, "PA1001");
        assert_eq!(page.orders[0].items[0].description, "Plano");
        assert_eq!(page.orders[0].items[0].quantity, 10);
        assert_eq!(page.orders[0].items[0].unit_price, 1540.05);
    }

    #[test]
    fn acl_maps_customers_payload_to_internal_contract() {
        let payload: ExternalCustomersPage = serde_json::from_str(
            r#"{
                "pagina": 1,
                "total_paginas": 1,
                "clientes": [{
                    "codigo": "000001",
                    "loja": "01",
                    "nome": "ACME Industria",
                    "cnpj": "12.345.678/0001-90",
                    "cidade": "Sao Paulo",
                    "uf": "SP",
                    "status": "Ativo"
                }]
            }"#,
        )
        .expect("external customers");
        let page = map_customers(payload);
        assert_eq!(page.page, 1);
        assert_eq!(page.total_pages, 1);
        assert_eq!(page.customers[0].code, "000001");
        assert_eq!(page.customers[0].store, "01");
        assert_eq!(page.customers[0].name, "ACME Industria");
        assert_eq!(page.customers[0].tax_id, "12.345.678/0001-90");
        assert_eq!(page.customers[0].city, "Sao Paulo");
        assert_eq!(page.customers[0].state, "SP");
        assert_eq!(page.customers[0].status, "Ativo");
    }

    #[test]
    fn adapter_builds_url_without_double_slash() {
        let adapter = HttpProtheusAdapter::new("http://localhost:4001/");
        assert_eq!(
            adapter.url("/mock/protheus/pedidos"),
            "http://localhost:4001/mock/protheus/pedidos"
        );
    }

    #[test]
    fn upstream_error_maps_to_stable_message() {
        let errors = upstream_error("context", "detail");
        assert_eq!(errors.as_slice()[0].message(), "upstream unavailable");
    }

    async fn spawn_capture_server(
        status: u16,
        captured: std::sync::Arc<std::sync::Mutex<Vec<Option<String>>>>,
    ) -> (String, tokio::task::JoinHandle<()>) {
        use axum::http::{HeaderMap, StatusCode};
        use axum::routing::get;
        use axum::{Json, Router};

        let app = Router::new().route(
            "/mock/protheus/pedidos",
            get(move |headers: HeaderMap| {
                let captured = captured.clone();
                async move {
                    let traceparent = headers
                        .get("traceparent")
                        .and_then(|value| value.to_str().ok())
                        .map(str::to_string);
                    captured.lock().expect("capture lock").push(traceparent);
                    (
                        StatusCode::from_u16(status).expect("valid status"),
                        Json(serde_json::json!({
                            "pagina": 1,
                            "total_paginas": 1,
                            "pedidos": []
                        })),
                    )
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{addr}"), handle)
    }

    #[tokio::test(flavor = "current_thread")]
    async fn adapter_propagates_traceparent_and_records_upstream_status() {
        use std::sync::{Arc, Mutex};

        use tracing::Instrument;

        use crate::telemetry::spans::test_support::capture_logs;

        let captured = Arc::new(Mutex::new(Vec::new()));
        let (base, server) = spawn_capture_server(200, captured.clone()).await;
        let adapter = HttpProtheusAdapter::new(base);
        let context = trace_context::parse_traceparent(
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        )
        .expect("context");
        let (buffer, guard) = capture_logs();
        let span = tracing::info_span!(
            "gateway_protheus",
            resource = "pedidos",
            cache = "MISS",
            upstream_status = tracing::field::Empty
        );
        let result = trace_context::with_trace_context(context.clone(), adapter.fetch_orders())
            .instrument(span.clone())
            .await;
        span.in_scope(|| tracing::debug!("adapter done"));
        drop(guard);
        server.abort();

        assert!(result.is_ok());
        let headers = captured.lock().expect("capture lock").clone();
        let sent = headers[0].clone().expect("traceparent sent");
        let parsed = trace_context::parse_traceparent(&sent).expect("sent traceparent valid");
        assert_eq!(parsed.trace_id, context.trace_id);
        assert_eq!(parsed.parent_id, context.span_id);
        assert_ne!(parsed.span_id, context.span_id);
        let logs = buffer.contents();
        assert!(
            logs.contains("\"upstream_status\":200"),
            "missing upstream status: {logs}"
        );
    }

    #[tokio::test]
    async fn adapter_omits_traceparent_outside_request_and_records_error_status() {
        use std::sync::{Arc, Mutex};

        use tracing::Instrument;

        let captured = Arc::new(Mutex::new(Vec::new()));
        let (base, server) = spawn_capture_server(500, captured.clone()).await;
        let adapter = HttpProtheusAdapter::new(base);
        let span = tracing::info_span!(
            "gateway_protheus",
            resource = "pedidos",
            upstream_status = tracing::field::Empty
        );
        let result = adapter.fetch_orders().instrument(span).await;
        server.abort();

        assert!(result.is_err());
        let headers = captured.lock().expect("capture lock").clone();
        assert_eq!(headers[0], None);
    }
}
