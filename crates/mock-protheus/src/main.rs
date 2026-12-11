use std::net::SocketAddr;

use mock_protheus::router;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let addr_raw = std::env::var("MOCK_BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:4001".into());
    let addr: SocketAddr = addr_raw.parse()?;

    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("mock-protheus listening on http://{addr}");
    axum::serve(listener, router()).await?;

    Ok(())
}
