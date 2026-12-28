use axum::http::StatusCode;
use ulid::Ulid;

use crate::common::{self, TestApp};

#[sqlx::test(migrations = "./migrations")]
async fn answers_404_for_an_unknown_id(pool: sqlx::PgPool) {
    let app = TestApp::new(pool);
    let (status, _) = common::send(
        app.http(),
        common::get(&format!("/api/v1/customers/{}", Ulid::generate())),
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn answers_422_for_a_malformed_id(pool: sqlx::PgPool) {
    let app = TestApp::new(pool);
    let (status, _) = common::send(app.http(), common::get("/api/v1/customers/not-a-ulid")).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
