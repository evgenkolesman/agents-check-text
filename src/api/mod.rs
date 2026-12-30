//! The HTTP side: reads requests, calls the service, writes responses.

mod errors;
mod scans;

use std::sync::Arc;

use axum::Router;
use axum::routing::{get, post};

use crate::service::ScanService;

/// Everything the application serves.
pub fn router(service: ScanService) -> Router {
    Router::new()
        .route("/ping", get(|| async { "pong" }))
        .route("/scans", post(scans::create).get(scans::list))
        .route("/scans/file", post(scans::upload))
        .route("/scans/{id}", get(scans::find))
        .with_state(Arc::new(service))
}
