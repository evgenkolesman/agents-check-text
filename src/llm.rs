//! The model behind an OpenAI-compatible API: Ollama, LM Studio, llama.cpp.

use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::AppError;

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

/// A trait, so that the tests can put a script in place of the model.
#[async_trait]
pub trait Model: Send + Sync {
    /// Answers with text, or with the tools it wants to be run. `tools` may be empty.
    async fn ask(&self, messages: &[Message], tools: &[Value]) -> Result<Message, AppError>;
}

pub struct OpenAi {
    client: reqwest::Client,
    url: String,
    model: String,
}

impl OpenAi {
    pub fn new(base_url: &str, model: &str) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(300)) // local models are slow
            .no_proxy()
            .build()
            .expect("HTTP client");
        let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
        Self {
            client,
            url,
            model: model.to_string(),
        }
    }
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[async_trait]
impl Model for OpenAi {
    async fn ask(&self, messages: &[Message], tools: &[Value]) -> Result<Message, AppError> {
        let mut body = json!({"model": self.model, "messages": messages});
        if !tools.is_empty() {
            body["tools"] = json!(tools);
        }
        let response = self
            .client
            .post(&self.url)
            .json(&body)
            .send()
            .await
            .map_err(model_error)?;
        let completion: Completion = response
            .error_for_status()
            .map_err(model_error)?
            .json()
            .await
            .map_err(model_error)?;
        let choice = completion.choices.into_iter().next();
        choice
            .map(|choice| choice.message)
            .ok_or_else(|| AppError::Model("an answer without choices".into()))
    }
}

fn model_error(error: reqwest::Error) -> AppError {
    AppError::Model(error.to_string())
}
