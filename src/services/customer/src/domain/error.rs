use thiserror::Error;
use validator::ValidationErrors;

use crate::domain::model::{Email, Nid};

pub type Result<T> = std::result::Result<T, CustomerError>;

#[derive(Debug, Error)]
pub enum CustomerError {
    #[error(
        "Inavid Country provided. The value {0} doesn't belongs to a valid or supported Country"
    )]
    InvalidCountry(String),
    #[error("Inavid Email provided. The value {0} is not a valid email")]
    InvalidEmail(String),
    #[error("Inavid NID provided. The value {0} doesn't belongs to a valid NID")]
    InvalidNid(String),
    #[error("Customer not found")]
    NotFound,
    #[error("The name is required")]
    NameRequired,
    #[error("The provided customer data is invalid. {0}")]
    ValidationError(String),
    #[error("The email {0} is already taken")]
    EmailTaken(Email),
    #[error("The NID {0} is already taken")]
    NidTaken(Nid),
    #[error("An error ocurred during the database connection")]
    DatabaseError(#[from] sqlx::Error),
    #[error("Unexpected error ocurred. {0}")]
    Unexpected(anyhow::Error),
}

impl From<anyhow::Error> for CustomerError {
    fn from(err: anyhow::Error) -> Self {
        CustomerError::Unexpected(err)
    }
}

impl From<ValidationErrors> for CustomerError {
    fn from(value: ValidationErrors) -> Self {
        CustomerError::ValidationError(value.to_string())
    }
}
