use buckme_proto::customer::GetCustomerRequest;
use buckme_proto::customer::get_customer_request::Lookup;

use crate::common::{self, TestApp};

#[sqlx::test(migrations = "./migrations")]
async fn gets_a_customer_by_id(pool: sqlx::PgPool) {
    let app = TestApp::new(pool);
    let seeded = common::seed_customer(&app).await;
    let mut client = app.grpc().await;
    let response = client
        .get_customer(GetCustomerRequest {
            lookup: Some(Lookup::Id(seeded.id.to_string())),
        })
        .await
        .unwrap()
        .into_inner();
    let customer = response.customer.unwrap();

    assert_eq!(customer.id, seeded.id.to_string());
    assert_eq!(customer.name, common::NAME);
    assert_eq!(customer.email, common::EMAIL);
    assert_eq!(customer.nid, common::NID);
}
