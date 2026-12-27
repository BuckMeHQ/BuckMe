use anyhow::Result;
use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::domain::error::CustomerError;
use crate::domain::model::{Customer, customer};
use crate::domain::repository::{CustomerRepository, InsertCustomerDto};

pub async fn migrate(pool: &PgPool) -> Result<()> {
    sqlx::raw_sql(include_str!("../../migrations/0001_init.sql"))
        .execute(pool)
        .await?;
    Ok(())
}

struct CustomerRow {
    id: String,
    name: String,
    email: String,
    nid: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<CustomerRow> for Customer {
    type Error = CustomerError;

    fn try_from(row: CustomerRow) -> Result<Self, Self::Error> {
        let nid = row.nid.try_into()?;
        let email = row.email.try_into()?;

        Ok(Customer {
            id: row.id,
            name: row.name,
            email,
            nid,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

#[derive(Clone)]
pub struct PgCustomerRepository {
    pool: PgPool,
}

impl PgCustomerRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn unexpected(err: sqlx::Error) -> CustomerError {
    CustomerError::Unexpected(err.into())
}

impl CustomerRepository for PgCustomerRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<Customer>, CustomerError> {
        let row = sqlx::query_as!(
            CustomerRow,
            "SELECT id, name, email, nid, created_at, updated_at
             FROM customers WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(unexpected)?;

        row.map(Customer::try_from).transpose()
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Customer>, CustomerError> {
        let row = sqlx::query_as!(
            CustomerRow,
            "SELECT id, name, email, nid, created_at, updated_at
             FROM customers WHERE name = $1",
            name
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(unexpected)?;

        row.map(Customer::try_from).transpose()
    }

    async fn insert(&self, dto: InsertCustomerDto) -> Result<(), CustomerError> {
        let nid = dto.nid.to_string();
        let inserted = sqlx::query!(
            "INSERT INTO customers (id, name, email, nid) VALUES ($1, $2, $3, $4) RETURNING *",
            &dto.id.to_string(),
            &dto.name,
            &dto.email,
            &nid
        )
        .execute(&self.pool)
        .await;

        match inserted {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(db)) if db.constraint() == Some("customers_email_key") => {
                Err(CustomerError::EmailTaken(dto.email))
            }
            Err(sqlx::Error::Database(db)) if db.constraint() == Some("customers_nid_key") => {
                Err(CustomerError::NidTaken(dto.nid))
            }
            Err(err) => Err(unexpected(err)),
        }
    }
}
