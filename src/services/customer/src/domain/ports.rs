use anyhow::Result;
use async_trait::async_trait;

use super::model::Customer;

#[async_trait]
pub trait CustomerEvents {
    async fn created(&self, customer: &Customer) -> Result<()>;
}
