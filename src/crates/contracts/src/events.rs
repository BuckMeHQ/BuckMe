use serde::{Deserialize, Serialize};
use ulid::Ulid;

pub const TOPIC_EXCHANGE: &str = "buckme.events";

pub mod customer {
    use super::*;

    pub mod created {
        use super::*;

        pub const CUSTOMER_CREATED: &str = "customer.created";

        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct CustomerCreated {
            pub customer_id: Ulid,
        }
    }
}
