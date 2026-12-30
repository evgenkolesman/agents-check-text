//! HTTP → service → agent → repository; the model and the database are stand-ins.

mod common;

use std::fs;
use std::sync::Arc;

use agents_check_text::api;
use agents_check_text::llm::Message;
use agents_check_text::service::ScanService;
use agents_check_text::workspace::Workspace;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{InMemory, ScriptedModel, says};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

fn application(replies: Vec<Message>) -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    let workspace = Workspace::new(dir.path()).unwrap();
    let model = Arc::new(ScriptedModel::new(replies));
    let service = ScanService::new(Arc::new(InMemory::default()), model, workspace);
    (dir, api::router(service))
}

async fn call(app: &Router, method: &str, uri: &str, body: &str) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn a_checked_folder_can_be_read_again() {
    let (_dir, app) = application(vec![says("no risks found")]);

    let (status, created) = call(&app, "POST", "/scans", r#"{"path": "src"}"#).await;

    assert_eq!(status, StatusCode::CREATED, "{created}");
    let scan: Value = serde_json::from_str(&created).unwrap();
    assert_eq!(scan["report"], json!("no risks found"));
    assert_eq!(scan["task"], json!("Check this folder for security problems."));
    let (status, found) = call(&app, "GET", &format!("/scans/{}", scan["id"].as_str().unwrap()), "").await;
    assert_eq!((status, found), (StatusCode::OK, created));
}

#[tokio::test]
async fn errors_have_their_statuses() {
    let (_dir, app) = application(vec![]); // the script is empty: the model "is down"

    let outside = call(&app, "POST", "/scans", r#"{"path": ".."}"#).await;
    let unknown = call(&app, "GET", "/scans/01900000-0000-7000-8000-000000000000", "").await;
    let no_model = call(&app, "POST", "/scans", r#"{"path": "src"}"#).await;

    assert_eq!(outside.0, StatusCode::BAD_REQUEST, "{}", outside.1);
    assert_eq!(unknown.0, StatusCode::NOT_FOUND);
    assert_eq!(
        no_model,
        (StatusCode::BAD_GATEWAY, "model is not available".to_string())
    );
}
