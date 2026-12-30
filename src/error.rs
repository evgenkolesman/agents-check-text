//! Errors of the application. `api` turns them into HTTP statuses.

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("scan not found")]
    NotFound,
    #[error("model is not available: {0}")]
    Model(String),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error), // #[from] lets `?` turn a sqlx error into this one
}
