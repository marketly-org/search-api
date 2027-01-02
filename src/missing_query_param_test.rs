use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use std::sync::Arc;
use tower::ServiceExt;
use crate::handlers::{search, health, ready};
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
async fn search_without_query_param_returns_400() {
    let res = app()
        .oneshot(
            Request::builder()
                .uri("/search")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let body_str = String::from_utf8_lossy(&body);
    assert!(body_str.contains("query") || body_str.contains("q") || body_str.contains("missing"));
    
    // Also verify that a valid search still works
    let res2 = app()
        .oneshot(
            Request::builder()
                .uri("/search?q=keyboard")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res2.status(), StatusCode::OK);
}
