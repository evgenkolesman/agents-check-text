//! The client of an OpenAI-compatible API: Ollama, LM Studio, llama.cpp.

use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Message, Model};
use crate::error::AppError;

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
