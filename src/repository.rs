//! Where the reports are kept.

use std::time::Duration;

use async_trait::async_trait;
use serde::Serialize;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

use crate::error::AppError;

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

pub struct Postgres {
    pool: PgPool,
}

impl Postgres {
    /// Connects and brings the schema up to date: the SQL of `migrations/` is built into the program.
    pub async fn connect(url: &str) -> Result<Self, AppError> {
        let pool = PgPoolOptions::new()
            .acquire_timeout(Duration::from_secs(5))
            .connect(url)
            .await?;
        sqlx::migrate!().run(&pool).await.map_err(sqlx::Error::from)?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl ScanRepository for Postgres {
    async fn save(&self, scan: &Scan) -> Result<(), AppError> {
        sqlx::query("INSERT INTO scans (id, path, task, report) VALUES ($1, $2, $3, $4)")
            .bind(scan.id)
            .bind(&scan.path)
            .bind(&scan.task)
            .bind(&scan.report)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn find(&self, id: Uuid) -> Result<Scan, AppError> {
        let scan = sqlx::query_as::<_, Scan>("SELECT id, path, task, report FROM scans WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        scan.ok_or(AppError::NotFound)
    }

    async fn find_all(&self) -> Result<Vec<Scan>, AppError> {
        let scans = sqlx::query_as::<_, Scan>("SELECT id, path, task, '' AS report FROM scans ORDER BY id")
            .fetch_all(&self.pool)
            .await?;
        Ok(scans)
    }
}
