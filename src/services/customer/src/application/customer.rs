use ulid::Ulid;
use validator::Validate;

use crate::domain::error::{CustomerError, Result};
use crate::domain::model::{Customer, Email, Nid};
use crate::domain::ports::CustomerEvents;
use crate::domain::repository::{CustomerRepository, InsertCustomerDto};

#[derive(Debug, Validate)]
pub struct CreateCustomerDto {
    #[validate(length(min = 3))]
    pub name: String,
    pub nid: Nid,
    pub email: Email,
}

pub struct CustomerService<R, E> {
    customers: R,
    events: E,
}

impl<R: CustomerRepository, E: CustomerEvents> CustomerService<R, E> {
    pub fn new(customers: R, events: E) -> Self {
        Self { customers, events }
    }

    pub async fn get(&self, id: Ulid) -> Result<Customer> {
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

    pub async fn create(&self, dto: CreateCustomerDto) -> Result<Customer> {
        dto.validate()?;

        let customer = self
            .customers
            .insert(InsertCustomerDto {
                id: Ulid::generate(),
                name: dto.name,
                nid: dto.nid,
                email: dto.email,
            })
            .await?;

        self.events.created(&customer).await?;
        tracing::info!(customer = %customer.id, "customer created");

        Ok(customer)
    }
}
