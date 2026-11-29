use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderValue, Method, StatusCode, header},
    routing::get,
};
use tower_http::cors::CorsLayer;

use crate::error;

/// Shared state of the handlers; the services of the features go here.
pub struct AppState {}

pub fn create_router(state: Arc<AppState>, cors_origins: Vec<HeaderValue>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(cors_origins)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE])
        .expose_headers([header::LOCATION, header::ETAG])
        .allow_credentials(true);

    Router::new()
        .route("/health", get(health))
        .fallback(error::not_found_route)
        .method_not_allowed_fallback(error::wrong_method)
        .layer(cors)
        .with_state(state)
}

/// Liveness probe: the process is up and serving requests.
async fn health() -> StatusCode {
    StatusCode::NO_CONTENT
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn app() -> Router {
        create_router(Arc::new(AppState {}), vec![])
    }

    #[tokio::test]
    async fn health_answers_no_content() -> Result<(), Box<dyn std::error::Error>> {
        let res = app()
            .oneshot(Request::get("/health").body(Body::empty())?)
            .await?;
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        Ok(())
    }

    #[tokio::test]
    async fn unknown_path_is_a_problem_document() -> Result<(), Box<dyn std::error::Error>> {
        let res = app()
            .oneshot(Request::get("/nope").body(Body::empty())?)
            .await?;
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            res.headers().get(header::CONTENT_TYPE),
            Some(&HeaderValue::from_static("application/problem+json"))
        );
        Ok(())
    }
}
