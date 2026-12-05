use axum::{
    body::{Body, Bytes},
    extract::DefaultBodyLimit,
    http::{header, HeaderMap, HeaderValue, Request, Response, StatusCode},
    middleware::{self, Next},
    routing::{get, post},
    Router,
};
use std::time::Instant;
use tower_http::services::ServeDir;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

const MAX_UPLOAD_BYTES: usize = 25 * 1024 * 1024;
const MIN_EXPECTED_TEXT_PER_PAGE: usize = 10;

async fn health() -> &'static str {
    "PaperFlow API is running"
}

async fn convert_pdf_handler(
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response<Body>, (StatusCode, String)> {
    let request_id = headers
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("unknown");
    let byte_count = body.len();
    let started = Instant::now();

    if byte_count == 0 {
        tracing::warn!(
            event = "conversion.rejected",
            request_id,
            reason = "empty_upload"
        );
        return Err((
            StatusCode::BAD_REQUEST,
            "The uploaded file is empty.".into(),
        ));
    }

    tracing::info!(
        event = "conversion.started",
        request_id,
        upload_bytes = byte_count,
        content_type = headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown")
    );

    match paperflow_core::convert_pdf(&body) {
        Ok(conversion) => {
            let elapsed_ms = started.elapsed().as_millis() as u64;
            let output_bytes = conversion.markdown.len();
            let expected_minimum = conversion
                .page_count
                .saturating_mul(MIN_EXPECTED_TEXT_PER_PAGE);
            let low_content = conversion.page_count > 0 && output_bytes < expected_minimum;

            if low_content {
                tracing::warn!(
                    event = "conversion.low_content",
                    request_id,
                    page_count = conversion.page_count,
                    output_bytes,
                    expected_minimum_bytes = expected_minimum,
                    reason = "output_below_minimum_text_threshold"
                );
            }

            tracing::info!(
                event = "conversion.completed",
                request_id,
                upload_bytes = byte_count,
                page_count = conversion.page_count,
                output_bytes,
                elapsed_ms,
                low_content
            );

            let mut response = Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, "text/markdown; charset=utf-8")
                .header("x-paperflow-page-count", conversion.page_count.to_string())
                .body(Body::from(conversion.markdown))
                .map_err(|error| {
                    tracing::error!(event = "response.build_failed", request_id, error = %error);
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Could not build conversion response.".into(),
                    )
                })?;

            if low_content {
                response.headers_mut().insert(
                    "x-paperflow-warning",
                    HeaderValue::from_static("Very little text was extracted for this page count. The PDF may be scanned or the extraction quality may be poor."),
                );
            }
            Ok(response)
        }
        Err(error) => {
            let elapsed_ms = started.elapsed().as_millis() as u64;
            tracing::error!(
                event = "conversion.failed",
                request_id,
                upload_bytes = byte_count,
                elapsed_ms,
                error = %error
            );
            Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("PaperFlow could not read this PDF. Reference: {request_id}"),
            ))
        }
    }
}

async fn request_logger(request: Request<Body>, next: Next) -> Response<Body> {
    let request_id = request
        .headers()
        .get("Rndr-Id")
        .or_else(|| request.headers().get("x-request-id"))
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let content_length = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("unknown")
        .to_owned();
    let request_header =
        HeaderValue::from_str(&request_id).unwrap_or_else(|_| HeaderValue::from_static("unknown"));
    let (mut parts, body) = request.into_parts();
    parts.headers.insert("x-request-id", request_header);
    let request = Request::from_parts(parts, body);
    let started = Instant::now();

    tracing::info!(
        event = "http.request.started",
        request_id = %request_id,
        method = %method,
        path = %path,
        content_length = %content_length
    );

    let mut response = next.run(request).await;
    let status = response.status();
    let elapsed_ms = started.elapsed().as_millis() as u64;
    if let Ok(value) = HeaderValue::from_str(&request_id) {
        response.headers_mut().insert("x-request-id", value);
    }

    tracing::info!(
        event = "http.request.completed",
        request_id = %request_id,
        method = %method,
        path = %path,
        status = status.as_u16(),
        elapsed_ms
    );
    response
}

#[tokio::main]
async fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();

    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3000);

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/convert", post(convert_pdf_handler))
        .fallback_service(ServeDir::new("frontend/dist").append_index_html_on_directories(true))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES))
        .layer(middleware::from_fn(request_logger));

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .expect("failed to bind API listener");

    tracing::info!(
        event = "server.started",
        port,
        max_upload_bytes = MAX_UPLOAD_BYTES
    );
    axum::serve(listener, app).await.expect("API server failed");
}
