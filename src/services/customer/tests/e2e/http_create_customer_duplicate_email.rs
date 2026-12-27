use axum::http::StatusCode;

use crate::common::{self, TestApp};

#[sqlx::test(migrations = "./migrations")]
async fn rejects_a_taken_email_without_publishing(pool: sqlx::PgPool) {
    let app = TestApp::new(pool);
    common::seed_customer(&app).await;

    let mut duplicate = common::new_customer();
    duplicate["nid"] = "NID:USA:987654321".into();

    let (status, _) = common::send(app.http(), common::post("/api/v1/customers", &duplicate)).await;

    assert_eq!(status, StatusCode::CONFLICT);
    assert!(app.events.created().is_empty());
}
