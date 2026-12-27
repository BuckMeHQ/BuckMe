use crate::domain::error::{CustomerError, Result};
use crate::domain::model::Customer;
use crate::domain::ports::CustomerEvents;
use crate::domain::repository::CustomerRepository;

pub struct CustomerService<R, E> {
    customers: R,
    events: E,
}

impl<R: CustomerRepository, E: CustomerEvents> CustomerService<R, E> {
    pub fn new(customers: R, events: E) -> Self {
        Self { customers, events }
    }

    pub async fn get(&self, id: &str) -> Result<Customer> {
        self.customers
            .find_by_id(id)
            .await?
            .ok_or(CustomerError::NotFound)
    }

    pub async fn find_by_name(&self, name: &str) -> Result<Customer> {
        self.customers
            .find_by_name(name)
            .await?
            .ok_or(CustomerError::NotFound)
    }

    pub async fn create(&self, name: &str) -> Result<Customer> {
        let customer = Customer::register(name)?;

        self.customers.insert(&customer).await?;
        self.events.created(&customer).await?;
        tracing::info!(customer = %customer.id, "customer created");

        Ok(customer)
    }
}
