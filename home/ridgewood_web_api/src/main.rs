use axum::routing::{get, post};
use axum::response::sse::{Sse, Event};
use axum::Json;
use std::net::SocketAddr;
use tokio::signal;
use ridgewood_marketing_api::Municipality;
use tower_http::cors::{Any, CorsLayer}; 

mod mcp_tools;
mod mcp_protocol;

use futures_util::stream::Stream;
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_credentials(false)
        .max_age(std::time::Duration::from_secs(3600));

    let app = axum::Router::new()
        .route("/towns/ridgewood", get(get_ridgewood))
        .route("/mcp/tools", get(list_mcp_tools))
        .route("/mcp/sse", get(mcp_sse_handler))
        .route("/mcp/message", post(mcp_protocol::handle_mcp_message)) 
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("DEBUG: Starting MCP Server on http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("DEBUG: Listener bound successfully.");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn list_mcp_tools() -> Json<Vec<mcp_tools::Tool>> {
    println!("DEBUG: Received request for /mcp/tools");
    Json(mcp_tools::list_tools())
}

async fn mcp_sse_handler() -> Sse<impl Stream<Item = Result<Event, std::convert::Infallible>>> {
    println!("DEBUG: New SSE connection established at /mcp/sse");
    let (tx, rx) = tokio::sync::mpsc::channel(32);

    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(20));
        loop {
            interval.tick().await;
            println!("DEBUG: Sending SSE keep-alive");
            let _ = tx.send(Event::default().data("\"keep_alive\"".to_string())).await;
        }
    });

    Sse::new(tokio_stream::wrappers::ReceiverStream::new(rx).map(Ok))
}

async fn get_ridgewood() -> Json<Municipality> {
    println!("DEBUG: Received request for /towns/ridgewood");
    let data = Municipality::get_ridgewood_data();
    Json(data)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("failed to listen for event");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => println!("\nDEBUG: Shutdown signal received (Ctrl+C)"),
        _ = terminate => println!("\nDEBUG: Shutdown signal received (SIGTERM)"),
    }
}

