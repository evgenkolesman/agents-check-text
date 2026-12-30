//! The HTTP side: reads requests, calls the service, writes responses.

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::AppError;
use crate::repository::Scan;
use crate::service::ScanService;

/// Everything the application serves.
pub fn router(service: ScanService) -> Router {
    Router::new()
        .route("/ping", get(|| async { "pong" }))
        .route("/scans", post(create).get(list))
        .route("/scans/{id}", get(find))
        .with_state(Arc::new(service))
}

#[derive(Deserialize)]
struct ScanRequest {
    #[serde(default)]
    path: String, // under the root; empty means the root itself
    task: Option<String>,
}

async fn create(
    State(service): State<Arc<ScanService>>,
    Json(request): Json<ScanRequest>,
) -> Result<(StatusCode, Json<Scan>), AppError> {
    let scan = service.scan(&request.path, request.task.as_deref()).await?;
    Ok((StatusCode::CREATED, Json(scan)))
}

async fn list(State(service): State<Arc<ScanService>>) -> Result<Json<Vec<Scan>>, AppError> {
    Ok(Json(service.find_all().await?))
}

async fn find(State(service): State<Arc<ScanService>>, Path(id): Path<Uuid>) -> Result<Json<Scan>, AppError> {
    Ok(Json(service.find(id).await?))
}

/// The one place that turns errors of the application into HTTP statuses.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::BadRequest(message) => (StatusCode::BAD_REQUEST, message.clone()),
            AppError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::Model(_) => (StatusCode::BAD_GATEWAY, "model is not available".to_string()),
            AppError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal error".to_string()),
        };
        if status.is_server_error() {
            tracing::error!("{self}"); // the client gets no details of our failures
        }
        (status, message).into_response()
    }
}
