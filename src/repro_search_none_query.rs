use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use std::sync::Arc;
use tower::ServiceExt;

// Import from the crate using `crate::` prefix since we're inside the crate
use crate::handlers::{search, SearchQuery};
use crate::index::SearchIndex;

#[tokio::test]
async fn search_without_query_returns_bad_request() {
    // Create a SearchIndex with seed catalog
    let index = Arc::new(SearchIndex::with_seed_catalog());
    
    // Build a minimal router with the search endpoint
    let app = Router::new()
        .route("/search", get(search))
        .with_state(index);
    
    // Send a request WITHOUT the q parameter
    let res = app
        .oneshot(
            Request::builder()
                .uri("/search")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    
    // The expected correct behavior: return 400 Bad Request
    // This test will FAIL on the buggy code (which panics at handlers.rs:21)
    // and PASS once the handler is fixed to return BadRequest for missing q
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    
    // Verify the response body is valid JSON with an error message
    let body = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    let resp: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(resp.get("error").is_some());
}
