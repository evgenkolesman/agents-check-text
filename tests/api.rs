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
    application_with(Arc::new(ScriptedModel::new(replies)))
}

fn application_with(model: Arc<ScriptedModel>) -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    let workspace = Workspace::new(dir.path()).unwrap();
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

/// Sends a form as a browser or `curl -F` would.
async fn upload(app: &Router, file_name: &str, content: &str) -> (StatusCode, String) {
    let body = format!(
        "--b\r\nContent-Disposition: form-data; name=\"task\"\r\n\r\ncheck it\r\n\
         --b\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\n\r\n{content}\r\n--b--\r\n"
    );
    let request = Request::post("/scans/file")
        .header("content-type", "multipart/form-data; boundary=b")
        .body(Body::from(body))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn a_sent_file_is_reviewed_as_untrusted_and_without_tools() {
    let model = Arc::new(ScriptedModel::new(vec![says("one risk")]));
    let (_dir, app) = application_with(model.clone());

    let (status, created) = upload(&app, "app.py", "password = '1'").await;

    assert_eq!(status, StatusCode::CREATED, "{created}");
    let scan: Value = serde_json::from_str(&created).unwrap();
    assert_eq!(
        (&scan["path"], &scan["task"], &scan["report"]),
        (&json!("upload:app.py"), &json!("check it"), &json!("one risk"))
    );
    let asked = model.asked.lock().unwrap();
    let (messages, tools) = &asked[0];
    assert_eq!(*tools, 0, "the model can do nothing but answer");
    let question = messages[1].content.clone().unwrap();
    let tag = question.lines().nth(2).unwrap().trim_matches(['<', '>']).to_string();
    assert!(tag.starts_with("untrusted-"), "{question}");
    assert!(question.ends_with(&format!("password = '1'\n</{tag}>")));
    assert!(messages[0].content.clone().unwrap().contains(&format!("<{tag}>")));
}

#[tokio::test]
async fn secrets_and_binaries_are_not_sent_to_the_model() {
    let (_dir, app) = application(vec![]); // a question to the model would fail the test with 502

    for (name, content) in [
        (".env", "TOKEN=1"),
        ("keys/server.pem", "x"),
        ("a.bin", "\0"),
        ("big.txt", &"a".repeat(100_001)),
    ] {
        let (status, body) = upload(&app, name, content).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{name}: {body}");
    }
}
