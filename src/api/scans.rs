//! The controller of the scans.

use std::sync::Arc;

use axum::Json;
use axum::extract::multipart::MultipartError;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use crate::error::AppError;
use crate::repository::Scan;
use crate::service::ScanService;

#[derive(Deserialize)]
pub(super) struct ScanRequest {
    #[serde(default)]
    path: String, // under the root; empty means the root itself
    task: Option<String>,
}

pub(super) async fn create(
    State(service): State<Arc<ScanService>>,
    Json(request): Json<ScanRequest>,
) -> Result<(StatusCode, Json<Scan>), AppError> {
    let scan = service.scan(&request.path, request.task.as_deref()).await?;
    Ok((StatusCode::CREATED, Json(scan)))
}

/// A file sent in the request itself: the form field "file", and "task" if wanted.
pub(super) async fn upload(
    State(service): State<Arc<ScanService>>,
    mut form: Multipart,
) -> Result<(StatusCode, Json<Scan>), AppError> {
    let mut file = None;
    let mut task = None;
    while let Some(field) = form.next_field().await.map_err(bad_form)? {
        match field.name() {
            Some("file") => {
                let name = field.file_name().unwrap_or("file").to_string();
                file = Some((name, field.bytes().await.map_err(bad_form)?));
            }
            Some("task") => task = Some(field.text().await.map_err(bad_form)?),
            _ => {} // another field is not an error
        }
    }
    let Some((name, content)) = file else {
        return Err(AppError::BadRequest("the form has no field \"file\"".into()));
    };
    let scan = service.scan_file(&name, &content, task.as_deref()).await?;
    Ok((StatusCode::CREATED, Json(scan)))
}

fn bad_form(error: MultipartError) -> AppError {
    AppError::BadRequest(error.body_text())
}

pub(super) async fn list(State(service): State<Arc<ScanService>>) -> Result<Json<Vec<Scan>>, AppError> {
    Ok(Json(service.find_all().await?))
}

pub(super) async fn find(
    State(service): State<Arc<ScanService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Scan>, AppError> {
    Ok(Json(service.find(id).await?))
}
