use axum::http::StatusCode;

use buckme_contracts::api::customer::CustomerDto;

use crate::common::{self, TestApp};

#[sqlx::test(migrations = "./migrations")]
async fn creates_a_customer(pool: sqlx::PgPool) {
    let app = TestApp::new(pool);
    let (status, body) = common::send(
        app.http(),
        common::post("/api/v1/customers", &common::new_customer()),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);

    let customer: CustomerDto = serde_json::from_slice(&body).unwrap();

    assert_eq!(customer.name, common::NAME);
    assert_eq!(customer.email, common::EMAIL);
    assert_eq!(customer.nid, common::NID);
}
