//! Where the reports are kept.

mod postgres;

use async_trait::async_trait;
use serde::Serialize;
use uuid::Uuid;

use crate::error::AppError;

pub use postgres::Postgres;

#[derive(Debug, Clone, PartialEq, Serialize, sqlx::FromRow)]
pub struct Scan {
    pub id: Uuid,
    pub path: String,
    pub task: String,
    pub report: String,
}

/// The service knows only this trait; the tests give it a list in memory.
#[async_trait]
pub trait ScanRepository: Send + Sync {
    async fn save(&self, scan: &Scan) -> Result<(), AppError>;
    async fn find(&self, id: Uuid) -> Result<Scan, AppError>;
    /// All scans without their reports, the oldest first (a UUIDv7 grows with time).
    async fn find_all(&self) -> Result<Vec<Scan>, AppError>;
}
