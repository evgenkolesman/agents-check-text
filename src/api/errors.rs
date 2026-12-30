//! The one place that turns errors of the application into HTTP statuses.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::error::AppError;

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
