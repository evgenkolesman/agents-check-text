// main only puts the parts together: config → repository → model → workspace → service → router → server.

use std::sync::Arc;

use agents_check_text::api;
use agents_check_text::config::Config;
use agents_check_text::llm::OpenAi;
use agents_check_text::repository::Postgres;
use agents_check_text::service::ScanService;
use agents_check_text::workspace::Workspace;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // no .env is fine (the environment may have everything), a broken one is not
    if let Err(error) = dotenvy::dotenv()
        && !error.not_found()
    {
        return Err(error.into());
    }
    tracing_subscriber::fmt::init();

    let config = Config::from_env()?;
    let repository = Postgres::connect(&config.database_url).await?;
    let model = OpenAi::new(&config.llm_base_url, &config.llm_model);
    let workspace = Workspace::new(&config.scan_root)?;
    let service = ScanService::new(Arc::new(repository), Arc::new(model), workspace);

    let listener = tokio::net::TcpListener::bind(&config.address).await?;
    tracing::info!(
        "listening on http://{}, folders under {}",
        config.address,
        config.scan_root.display()
    );
    axum::serve(listener, api::router(service)).await?;
    Ok(())
}
