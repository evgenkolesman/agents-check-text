use std::sync::Arc;

use uuid::Uuid;

use crate::agent::{self, Agent};
use crate::error::AppError;
use crate::llm::Model;
use crate::repository::{Scan, ScanRepository};
use crate::workspace::{self, Workspace};

const DEFAULT_TASK: &str = "Check this folder for security problems.";

pub struct ScanService {
    repository: Arc<dyn ScanRepository>,
    model: Arc<dyn Model>,
    workspace: Workspace,
}

impl ScanService {
    pub fn new(repository: Arc<dyn ScanRepository>, model: Arc<dyn Model>, workspace: Workspace) -> Self {
        Self {
            repository,
            model,
            workspace,
        }
    }

    /// Lets the agent look at a folder under the root and keeps its report.
    pub async fn scan(&self, path: &str, task: Option<&str>) -> Result<Scan, AppError> {
        let folder = self.workspace.open(path)?;
        let task = task_or_default(task);
        let report = Agent::new(self.model.as_ref(), &folder).run(task).await?;
        self.keep(path.to_string(), task, report).await
    }

    /// Reviews a file sent with the request and keeps the report.
    pub async fn scan_file(&self, name: &str, content: &[u8], task: Option<&str>) -> Result<Scan, AppError> {
        let text = workspace::uploaded_text(name, content)?;
        let task = task_or_default(task);
        let report = agent::review_file(self.model.as_ref(), name, &text, task).await?;
        self.keep(format!("upload:{name}"), task, report).await
    }

    async fn keep(&self, path: String, task: &str, report: String) -> Result<Scan, AppError> {
        let scan = Scan {
            id: Uuid::now_v7(),
            path,
            task: task.to_string(),
            report,
        };
        self.repository.save(&scan).await?;
        Ok(scan)
    }

    pub async fn find(&self, id: Uuid) -> Result<Scan, AppError> {
        self.repository.find(id).await
    }

    pub async fn find_all(&self) -> Result<Vec<Scan>, AppError> {
        self.repository.find_all().await
    }
}

fn task_or_default(task: Option<&str>) -> &str {
    task.map(str::trim)
        .filter(|task| !task.is_empty())
        .unwrap_or(DEFAULT_TASK)
}
