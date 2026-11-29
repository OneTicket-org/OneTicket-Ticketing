//! The single mapping point: every failure of the service becomes an RFC 9457
//! problem document here, and nowhere else.

use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::json;

pub enum AppError {
    /// The URL names nothing.
    NotFound(String),
    /// Any other status, for example 405 or 415: the problem type stays `about:blank`.
    Other(StatusCode, String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, slug, detail) = match self {
            AppError::NotFound(d) => (StatusCode::NOT_FOUND, Some(("not-found", "Not found")), d),
            AppError::Other(status, d) => (status, None, d),
        };
        let body = match slug {
            Some((slug, title)) => json!({
                "type": format!("https://tickets.example.com/problems/{slug}"),
                "title": title,
                "status": status.as_u16(),
                "detail": detail,
            }),
            None => json!({
                "title": status.canonical_reason().unwrap_or("Error"),
                "status": status.as_u16(),
                "detail": detail,
            }),
        };
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            body.to_string(),
        )
            .into_response()
    }
}

pub async fn not_found_route() -> AppError {
    AppError::NotFound("no resource at this path".to_string())
}

pub async fn wrong_method() -> AppError {
    AppError::Other(
        StatusCode::METHOD_NOT_ALLOWED,
        "method not supported on this path".to_string(),
    )
}
