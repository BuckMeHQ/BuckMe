use chrono::{DateTime, Utc};

use crate::domain::{error::CustomerError, model::Nid};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Customer {
    pub id: String,
    pub name: String,
    pub nid: Nid,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Customer {
    /// A new customer with a fresh id. The name is trimmed and must not be empty.
    pub fn register(name: &str) -> Result<Self, CustomerError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(CustomerError::NameRequired);
        }
        Ok(Customer {
            id: ulid::Ulid::generate().to_string(),
            name: name.to_string(),
            nid: todo!(),
            email: todo!(),
            created_at: todo!(),
            updated_at: todo!(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_trimmed() {
        assert_eq!(Customer::register("  Ada  ").unwrap().name, "Ada");
    }

    #[test]
    fn a_blank_name_is_refused() {
        assert!(matches!(
            Customer::register("   "),
            Err(CustomerError::NameRequired)
        ));
    }
}
