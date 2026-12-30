//! Stand-ins for the model and the database, shared by the tests.

#![allow(dead_code)] // each test file uses a part of this

use std::sync::Mutex;

use agents_check_text::error::AppError;
use agents_check_text::llm::{FunctionCall, Message, Model, ToolCall};
use agents_check_text::repository::{Scan, ScanRepository};
use async_trait::async_trait;
use serde_json::Value;
use uuid::Uuid;

/// Answers with the prepared messages one by one and remembers what it was asked.
#[derive(Default)]
pub struct ScriptedModel {
    replies: Mutex<Vec<Message>>,
    pub asked: Mutex<Vec<(Vec<Message>, usize)>>, // the messages and the number of tools
}

impl ScriptedModel {
    pub fn new(replies: Vec<Message>) -> Self {
        Self {
            replies: Mutex::new(replies),
            asked: Mutex::default(),
        }
    }
}

#[async_trait]
impl Model for ScriptedModel {
    async fn ask(&self, messages: &[Message], tools: &[Value]) -> Result<Message, AppError> {
        self.asked.lock().unwrap().push((messages.to_vec(), tools.len()));
        let mut replies = self.replies.lock().unwrap();
        if replies.is_empty() {
            return Err(AppError::Model("the script has ended".into()));
        }
        Ok(replies.remove(0))
    }
}

pub fn says(text: &str) -> Message {
    Message::new("assistant", text)
}

pub fn calls(tool: &str, arguments: &str) -> Message {
    let function = FunctionCall {
        name: tool.into(),
        arguments: arguments.into(),
    };
    let call = ToolCall {
        id: "call_1".into(),
        kind: "function".into(),
        function,
    };
    Message {
        tool_calls: Some(vec![call]),
        content: None,
        ..Message::new("assistant", "")
    }
}

#[derive(Default)]
pub struct InMemory {
    scans: Mutex<Vec<Scan>>,
}

#[async_trait]
impl ScanRepository for InMemory {
    async fn save(&self, scan: &Scan) -> Result<(), AppError> {
        self.scans.lock().unwrap().push(scan.clone());
        Ok(())
    }

    async fn find(&self, id: Uuid) -> Result<Scan, AppError> {
        let scans = self.scans.lock().unwrap();
        scans
            .iter()
            .find(|scan| scan.id == id)
            .cloned()
            .ok_or(AppError::NotFound)
    }

    async fn find_all(&self) -> Result<Vec<Scan>, AppError> {
        Ok(self.scans.lock().unwrap().clone())
    }
}
