//! What the model may call: only reading.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::llm::FunctionCall;
use crate::workspace::Workspace;

pub(super) fn descriptions() -> Vec<Value> {
    vec![
        json!({"type": "function", "function": {
            "name": "list_files",
            "description": "List all files of the folder",
            "parameters": {"type": "object", "properties": {}}
        }}),
        json!({"type": "function", "function": {
            "name": "read_file",
            "description": "Read a text file of the folder",
            "parameters": {"type": "object",
                "properties": {"path": {"type": "string", "description": "path from list_files"}},
                "required": ["path"]}
        }}),
    ]
}

/// Returns what the model will read; its own mistakes too, so that it can correct itself.
pub(super) fn run(folder: &Workspace, call: &FunctionCall) -> String {
    #[derive(Deserialize)]
    struct Arguments {
        path: String,
    }

    match call.name.as_str() {
        "list_files" => list_files(folder),
        "read_file" => match serde_json::from_str::<Arguments>(&call.arguments) {
            Ok(arguments) => folder
                .read(&arguments.path)
                .unwrap_or_else(|error| format!("error: {error}")),
            Err(_) => "error: the arguments must be {\"path\": \"...\"}".to_string(),
        },
        other => format!("error: no tool {other}"),
    }
}

fn list_files(folder: &Workspace) -> String {
    match folder.list() {
        Ok(entries) => {
            let lines: Vec<String> = entries
                .into_iter()
                .map(|entry| match entry.secret {
                    true => format!("{} (may hold secrets, not readable)", entry.path),
                    false => entry.path,
                })
                .collect();
            lines.join("\n")
        }
        Err(error) => format!("error: cannot list the folder: {error}"),
    }
}
