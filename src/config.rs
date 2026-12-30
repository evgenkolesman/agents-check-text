//! Settings come from environment variables; `.env` fills in only what is not set.

use std::env;
use std::path::PathBuf;

pub struct Config {
    pub database_url: String,
    pub address: String,
    pub scan_root: PathBuf,
    pub llm_base_url: String,
    pub llm_model: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let database_url =
            env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set: copy .env.example to .env")?;
        Ok(Self {
            database_url,
            // only this machine by default: whoever reaches the service can have folders read
            address: var_or("APP_ADDRESS", "127.0.0.1:8095"),
            // only folders under this one can be checked
            scan_root: PathBuf::from(var_or("SCAN_ROOT", ".")),
            llm_base_url: var_or("LLM_BASE_URL", "http://localhost:11434/v1"),
            llm_model: var_or("LLM_MODEL", "qwen3:4b"),
        })
    }
}

fn var_or(name: &str, default: &str) -> String {
    env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}
