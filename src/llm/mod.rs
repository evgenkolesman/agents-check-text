//! What the application knows about a model. `openai` talks to a real one, the tests put a script in its place.

mod openai;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::AppError;

pub use openai::OpenAi;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String, // system, user, assistant or tool
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>, // which call a "tool" message answers
}

impl Message {
    pub fn new(role: &str, content: impl Into<String>) -> Self {
        Self {
            role: role.to_string(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
        }
    }

    pub fn tool(call_id: String, result: String) -> Self {
        Self {
            tool_call_id: Some(call_id),
            ..Self::new("tool", result)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: FunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String, // a JSON object written into a string
}

#[async_trait]
pub trait Model: Send + Sync {
    /// Answers with text, or with the tools it wants to be run. `tools` may be empty.
    async fn ask(&self, messages: &[Message], tools: &[Value]) -> Result<Message, AppError>;
}
