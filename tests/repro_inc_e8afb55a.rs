use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use std::sync::Arc;

#[tokio::test]
async fn search_missing_query_returns_bad_request() {
    use search_api::handlers::search;
    use search_api::index::SearchIndex;
    use tower::ServiceExt;

    let index = Arc::new(SearchIndex::with_seed_catalog());
    let app = Router::new().route("/search", get(search)).with_state(index);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/search")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // The response should have a 400 Bad Request status
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
