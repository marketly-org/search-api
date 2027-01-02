use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use std::sync::Arc;
use tower::ServiceExt;

use crate::handlers::{search, ready, health};
use crate::index::SearchIndex;

fn app() -> Router {
    let index = Arc::new(SearchIndex::with_seed_catalog());
    Router::new()
        .route("/search", get(search))
        .route("/health", get(health))
        .route("/ready", get(ready))
        .with_state(index)
}

#[tokio::test]
async fn search_without_query_returns_bad_request() {
    let res = app()
        .oneshot(
            Request::builder()
                .uri("/search")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // When the fix is applied, this should return 400 Bad Request
    // Without the fix, this will panic instead of returning a response
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn search_with_only_limit_returns_bad_request() {
    let res = app()
        .oneshot(
            Request::builder()
                .uri("/search?limit=10")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // When the fix is applied, missing q parameter should return 400 Bad Request
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}
