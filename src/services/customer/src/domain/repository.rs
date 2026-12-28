use async_trait::async_trait;
use ulid::Ulid;

use crate::domain::model::{Email, Nid};

use super::error::Result;
use super::model::Customer;

#[derive(Debug)]
pub struct InsertCustomerDto {
    pub id: Ulid,
    pub name: String,
    pub nid: Nid,
    pub email: Email,
}

#[async_trait]
pub trait CustomerRepository: Send + Sync + 'static {
    async fn find_by_id(&self, id: Ulid) -> Result<Option<Customer>>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Customer>>;
    async fn insert(&self, dto: InsertCustomerDto) -> Result<Customer>;
}
