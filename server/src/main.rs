use axum::{
    body::{Body, Bytes},
    extract::DefaultBodyLimit,
    http::{header, Response, StatusCode},
    routing::{get, post},
    Router,
};

async fn health() -> &'static str {
    "PaperFlow API is running"
}

async fn convert_pdf_handler(
    body: Bytes,
) -> Result<Response<Body>, (StatusCode, String)> {
    let conversion = paperflow_core::convert_pdf(&body)
        .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))?;

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/markdown; charset=utf-8")
        .header("x-paperflow-page-count", conversion.page_count.to_string())
        .body(Body::from(conversion.markdown))
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/convert", post(convert_pdf_handler))
        .layer(DefaultBodyLimit::max(25 * 1024 * 1024));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind API listener");

    println!("PaperFlow API listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("API server failed");
}
