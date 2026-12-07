use axum::routing::{get};
use axum::Json;
use std::net::SocketAddr;
use tokio::signal;
use ridgewood_marketing_api::Municipality;
use tower_http::cors::{Any, CorsLayer}; 

mod mcp_tools;

use rmcp::{
    transport::streamable_http_server::{
        StreamableHttpService, StreamableHttpServerConfig, session::local::LocalSessionManager,
    },
    ServiceExt,
};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_credentials(false)
        .max_age(std::time::Duration::from_secs(3600));

    let config = StreamableHttpServerConfig::default().with_json_response(true);
    
    // MarketingTools now implements ServerHandler automatically via the tool_router macro
    let mcp_service = StreamableHttpService::new(
        || Ok(Arc::new(mcp_tools::MarketingTools)),
        LocalSessionManager::default().into(),
        config,
    );

    let app = axum::Router::new()
        .route("/towns/ridgewood", get(get_ridgewood))
        .route_service("/mcp", mcp_service)
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("DEBUG: Starting MCP Server on http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn get_ridgewood() -> Json<Municipality> {
    Json(Municipality::get_ridgewood_data())
}

async fn shutdown_signal() {
    let ctrl_c = async { signal::ctrl_c().await.expect("failed to listen for event"); };
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv().await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => println!("\nDEBUG: Shutdown signal received (Ctrl+C)"),
        _ = terminate => println!("\nDEBUG: Shutdown signal received (SIGTERM)"),
    }
}
