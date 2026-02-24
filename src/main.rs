use axum::{routing::get, Json, Router};
use serde::Serialize;
use std::net::SocketAddr;
use tracing::info;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .with_target(false)
        .compact()
        .init();

    let app = Router::new()
        .route("/health", get(health))
        .route("/latency/probe", get(latency_probe));

    let addr: SocketAddr = "0.0.0.0:8080".parse().expect("valid address");
    info!("starting rust-low-latency-engine-poc on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind listener");

    axum::serve(listener, app).await.expect("server run");
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: "rust-low-latency-engine-poc",
    })
}

async fn latency_probe() -> Json<serde_json::Value> {
    // Lightweight endpoint used to measure request roundtrip and service overhead.
    Json(serde_json::json!({
        "probe": "latency",
        "status": "ok"
    }))
}
