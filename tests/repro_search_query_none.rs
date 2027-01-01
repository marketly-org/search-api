use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use std::sync::Arc;
use tower::ServiceExt;

use search_api::handlers::search;
use search_api::index::SearchIndex;

#[tokio::test]
async fn search_without_query_param_returns_bad_request() {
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

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body_bytes = hyper::body::to_bytes(response.into_body()).await.unwrap();
    let body_text = String::from_utf8(body_bytes.to_vec()).unwrap();
    assert!(body_text.contains("Missing query parameter 'q'"));
}
