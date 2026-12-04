use axum::{routing::get, Router};

async fn health() -> &'static str {
    "PaperFlow API scaffold is running"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(health));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind API listener");

    println!("PaperFlow API listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("API server failed");
}
