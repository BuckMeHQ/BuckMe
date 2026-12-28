use anyhow::Result;
use async_trait::async_trait;

use buckme_contracts::events::customer::created::{CUSTOMER_CREATED, CustomerCreated};
use buckme_messaging::Channel;

use crate::domain::model::customer::Customer;
use crate::domain::ports::CustomerEvents;

#[derive(Clone)]
pub struct AmqpCustomerEvents {
    channel: Channel,
}

impl AmqpCustomerEvents {
    pub fn new(channel: Channel) -> Self {
        Self { channel }
    }
}

#[async_trait]
impl CustomerEvents for AmqpCustomerEvents {
    async fn created(&self, customer: &Customer) -> Result<()> {
        buckme_messaging::publish(
            &self.channel,
            CUSTOMER_CREATED,
            &CustomerCreated {
                customer_id: customer.id,
            },
        )
        .await
    }
}
