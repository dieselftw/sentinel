use std::sync::Arc;

use axum::{extract::Request, response::IntoResponse, routing::get, Router};

mod config;
mod detector;
mod garak;
mod injector;
mod logger;
mod proxy;

async fn healthz() -> impl IntoResponse {
    "ok"
}

#[tokio::main]
async fn main() {
    logger::init();

    tracing::info!("Starting Sentinel proxy server...");

    let cfg: Arc<config::AppConfig> = match config::AppConfig::from_env() {
        Ok(c) => Arc::new(c),
        Err(e) => {
            eprintln!("Failed to load config: {}", e);
            std::process::exit(1);
        }
    };

    let proxy: Arc<proxy::Proxy> = match proxy::Proxy::new(cfg.clone()) {
        Ok(p) => Arc::new(p),
        Err(e) => {
            eprintln!("Failed to init proxy: {}", e);
            std::process::exit(1);
        }
    };

    let app = Router::new()
        .route("/healthz", get(healthz))
        .fallback(move |req: Request| {
            let proxy = proxy.clone();
            async move {
                match proxy.handle(req).await {
                    Ok(resp) => resp,
                    Err((status, msg)) => (status, msg).into_response(),
                }
            }
        });

    let addr = cfg.bind_addr;
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
