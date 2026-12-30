//! The repository against a real PostgreSQL that is started in Docker for this test.

use agents_check_text::error::AppError;
use agents_check_text::repository::{Postgres, Scan, ScanRepository};
use testcontainers_modules::postgres::Postgres as PostgresImage;
use testcontainers_modules::testcontainers::ImageExt;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use uuid::Uuid;

#[tokio::test]
async fn saves_and_reads_scans() {
    // the container is removed when this variable goes out of scope
    let container = PostgresImage::default()
        .with_tag("14.9")
        .start()
        .await
        .expect("Docker must be running");
    let host = container.get_host().await.unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let repository = Postgres::connect(&format!("postgres://postgres:postgres@{host}:{port}/postgres"))
        .await
        .unwrap();
    let scan = Scan {
        id: Uuid::now_v7(),
        path: "src".into(),
        task: "check".into(),
        report: "отчёт".into(),
    };

    repository.save(&scan).await.unwrap();

    assert_eq!(repository.find(scan.id).await.unwrap(), scan);
    assert_eq!(
        repository.find_all().await.unwrap(),
        [Scan {
            report: String::new(),
            ..scan
        }]
    );
    assert!(matches!(repository.find(Uuid::now_v7()).await, Err(AppError::NotFound)));
}
