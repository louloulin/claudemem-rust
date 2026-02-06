//! API middleware

use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};

/// Logging middleware
pub async fn logging_middleware(
    req: Request,
    next: Next,
) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    tracing::info!("{} {}", method, uri);
    next.run(req).await
}
