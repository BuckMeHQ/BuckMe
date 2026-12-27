use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

pub mod customer {
    use super::*;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SearchCustomerQuery {
        pub name: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CustomerDto {
        pub id: Ulid,
        pub name: String,
        pub email: String,
        pub nid: String,
        pub created_at: DateTime<Utc>,
        pub updated_at: DateTime<Utc>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct CreateCustomerDto {
        pub name: String,
        pub email: String,
        pub nid: String,
    }
}
