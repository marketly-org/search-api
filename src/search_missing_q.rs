use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use std::sync::Arc;
use tower::ServiceExt;

// Re-use the same SearchIndex from the production codebase
use crate::index::SearchIndex;
use crate::handlers::{self, SearchQuery};

fn app() -> Router {
    let index = Arc::new(SearchIndex::with_seed_catalog());
    Router::new()
        .route("/search", get(handlers::search))
        .with_state(index)
}

#[tokio::test]
async fn search_without_query_returns_400() {
    // When q parameter is missing, the handler panics.
    // The correct behavior is to return a 400 Bad Request.
    let res = app()
        .oneshot(
            Request::builder()
                .uri("/search")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert that we get a proper error response, not a panic
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}
