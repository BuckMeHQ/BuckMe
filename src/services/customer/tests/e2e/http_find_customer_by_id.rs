use axum::http::StatusCode;

use buckme_contracts::api::customer::CustomerDto;

use crate::common::{self, TestApp};

#[sqlx::test(migrations = "./migrations")]
async fn finds_a_customer_by_id(pool: sqlx::PgPool) {
    let app = TestApp::new(pool);
    let seeded = common::seed_customer(&app).await;
    let (status, body) = common::send(
        app.http(),
        common::get(&format!("/api/v1/customers/{}", seeded.id)),
    )
    .await;

    assert_eq!(status, StatusCode::OK);

    let customer: CustomerDto = serde_json::from_slice(&body).unwrap();

    assert_eq!(customer.id, seeded.id);
    assert_eq!(customer.email, common::EMAIL);
}
