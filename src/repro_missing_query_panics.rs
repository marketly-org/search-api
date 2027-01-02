//! Reproduction test for bug: calling GET /search without a `q` parameter
//! causes a panic in src/handlers.rs:21 due to unwrapping a None value.
//!
//! This test exercises the real production code end-to-end, using in-process
//! axum test utilities. It sends a request missing the required `q` query
//! parameter and asserts that the server returns a proper HTTP 400 Bad Request
//! response instead of panicking.

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use std::sync::Arc;
use tower::ServiceExt;

// Import the production handler and index module directly from the crate.
use crate::handlers;
use crate::index::SearchIndex;

/// Build the same application router as production, seeded with real catalog data.
fn app() -> Router {
    let index = Arc::new(SearchIndex::with_seed_catalog());
    Router::new()
        .route("/search", get(handlers::search))
        .route("/health", get(handlers::health))
        .route("/ready", get(handlers::ready))
        .with_state(index)
}

#[tokio::test]
async fn search_missing_query_returns_400_not_panics() {
    // Arrange: send a GET /search request with NO `q` parameter.
    let app = app();

    // Act
    let response = app
        .oneshot(
            Request::builder()
                .uri("/search")         // <-- missing ?q=... parameter
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert: the handler should return HTTP 400 Bad Request,
    // NOT panic due to an unwrap on None.
    assert_eq!(
        response.status(),
        StatusCode::BAD_REQUEST,
        "Expected 400 Bad Request when 'q' parameter is missing; got {}",
        response.status()
    );

    // Also verify the response body contains a meaningful error message.
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(
        json["error"].is_string(),
        "Response should contain an 'error' field with a message"
    );
}
