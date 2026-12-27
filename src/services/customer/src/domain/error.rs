use thiserror::Error;

pub type Result<T> = std::result::Result<T, CustomerError>;

#[derive(Debug, Error)]
pub enum CustomerError {
    #[error("Inavid Country provided. The value {0} doesn't belongs to a valid or supported Country")]
    InvalidCountry(String),
    #[error("Inavid NID provided. The value {0} doesn't belongs to a valid NID")]
    InvalidNid(String),
    #[error("Customer not found")]
    NotFound,
    #[error("The name is required")]
    NameRequired,
    #[error("Unexpected error ocurred. {0}")]
    Unexpected(anyhow::Error),
}

impl From<anyhow::Error> for CustomerError {
    fn from(err: anyhow::Error) -> Self {
        CustomerError::Unexpected(err)
    }
}
