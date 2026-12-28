//! Shared preparation for the e2e tests: the application wired over the
//! test database, a recording event publisher, and HTTP / gRPC clients.

use std::sync::{Arc, Mutex};

use anyhow::Result;
use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde::Serialize;
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio_stream::wrappers::TcpListenerStream;
use tonic::transport::{Channel, Server};
use tower::ServiceExt;
use ulid::Ulid;

use buckme_customer::application::customer::CustomerService;
use buckme_customer::domain::model::Customer;
use buckme_customer::domain::ports::CustomerEvents;
use buckme_customer::infrastructure::postgres::PgCustomerRepository;
use buckme_customer::interface;
use buckme_proto::customer::customer_service_client::CustomerServiceClient;

pub const NAME: &str = "Jane Doe";
pub const EMAIL: &str = "jane.doe@example.com";
pub const NID: &str = "NID:USA:123456789";

#[derive(Clone, Default)]
pub struct RecordedEvents {
    created: Arc<Mutex<Vec<Ulid>>>,
}

impl RecordedEvents {
    pub fn created(&self) -> Vec<Ulid> {
        self.created.lock().unwrap().clone()
    }
}

#[async_trait]
impl CustomerEvents for RecordedEvents {
    async fn created(&self, customer: &Customer) -> Result<()> {
        self.created.lock().unwrap().push(customer.id);
        Ok(())
    }
}

pub type Service = CustomerService<PgCustomerRepository, RecordedEvents>;

pub struct TestApp {
    pub service: Arc<Service>,
    pub events: RecordedEvents,
}

impl TestApp {
    pub fn new(pool: PgPool) -> Self {
        let events = RecordedEvents::default();
        let service = Arc::new(CustomerService::new(
            PgCustomerRepository::new(pool),
            events.clone(),
        ));
        Self { service, events }
    }

    pub fn http(&self) -> Router {
        interface::http::router::router(self.service.clone())
    }

    pub async fn grpc(&self) -> CustomerServiceClient<Channel> {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = interface::grpc::server(self.service.clone());

        tokio::spawn(async move {
            Server::builder()
                .add_service(server)
                .serve_with_incoming(TcpListenerStream::new(listener))
                .await
                .unwrap();
        });

        CustomerServiceClient::connect(format!("http://{addr}"))
            .await
            .unwrap()
    }
}

pub fn request(method: Method, uri: &str, body: Option<&impl Serialize>) -> Request<Body> {
    let builder = Request::builder().method(method).uri(uri);
    match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(body).unwrap())),
        None => builder.body(Body::empty()),
    }
    .unwrap()
}

pub fn get(uri: &str) -> Request<Body> {
    request(Method::GET, uri, None::<&()>)
}

pub fn post(uri: &str, body: &impl Serialize) -> Request<Body> {
    request(Method::POST, uri, Some(body))
}

pub async fn send(router: Router, request: Request<Body>) -> (StatusCode, Vec<u8>) {
    let response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, body.to_vec())
}

pub fn new_customer() -> serde_json::Value {
    serde_json::json!({ "name": NAME, "email": EMAIL, "nid": NID })
}

pub async fn seed_customer(app: &TestApp) -> Customer {
    let customer = app
        .service
        .create(buckme_customer::application::customer::CreateCustomerDto {
            name: NAME.to_string(),
            nid: NID.to_string().try_into().unwrap(),
            email: EMAIL.to_string().try_into().unwrap(),
        })
        .await
        .unwrap();
    app.events.created.lock().unwrap().clear();
    customer
}
