use buckme_proto::customer::GetCustomerRequest;
use buckme_proto::customer::get_customer_request::Lookup;
use tonic::Code;
use ulid::Ulid;

use crate::common::TestApp;

#[sqlx::test(migrations = "./migrations")]
async fn answers_not_found_for_an_unknown_id(pool: sqlx::PgPool) {
    let app = TestApp::new(pool);
    let mut client = app.grpc().await;
    let status = client
        .get_customer(GetCustomerRequest {
            lookup: Some(Lookup::Id(Ulid::generate().to_string())),
        })
        .await
        .unwrap_err();

    assert_eq!(status.code(), Code::NotFound);
}

#[sqlx::test(migrations = "./migrations")]
async fn answers_invalid_argument_without_a_lookup(pool: sqlx::PgPool) {
    let app = TestApp::new(pool);
    let mut client = app.grpc().await;
    let status = client
        .get_customer(GetCustomerRequest { lookup: None })
        .await
        .unwrap_err();

    assert_eq!(status.code(), Code::InvalidArgument);
}
