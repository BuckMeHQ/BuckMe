use async_trait::async_trait;

use super::error::Result;
use super::model::Customer;

#[async_trait]
pub trait CustomerRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<Customer>>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Customer>>;
    async fn insert(&self, customer: &Customer) -> Result<()>;
}
