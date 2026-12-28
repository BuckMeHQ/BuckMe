use anyhow::Result;
use async_trait::async_trait;

use super::model::Customer;

#[async_trait]
pub trait CustomerEvents: Send + Sync + 'static {
    async fn created(&self, customer: &Customer) -> Result<()>;
}
