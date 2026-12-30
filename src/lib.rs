//! A checker of folders.
//!
//! HTTP (`api`) → `service` → `agent` (a model with two read-only tools over a `workspace`) → `repository`.

pub mod agent;
pub mod api;
pub mod config;
pub mod error;
pub mod llm;
pub mod repository;
pub mod service;
pub mod workspace;
