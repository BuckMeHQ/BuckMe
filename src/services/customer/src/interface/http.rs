//! REST API: translates HTTP to use cases and domain errors to status codes.

pub mod router;

use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::application::customer::CustomerService;
use crate::domain::error::CustomerError;

type Service<R, E> = Arc<CustomerService<R, E>>;

pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        (self.status, self.message).into_response()
    }
}

impl From<CustomerError> for ApiError {
    fn from(value: CustomerError) -> Self {
        match value {
            CustomerError::NotFound => Self {
                status: StatusCode::NOT_FOUND,
                message: value.to_string(),
            },
            CustomerError::EmailTaken(_) | CustomerError::NidTaken(_) => Self {
                status: StatusCode::CONFLICT,
                message: value.to_string(),
            },
            CustomerError::InvalidCountry(_)
            | CustomerError::InvalidEmail(_)
            | CustomerError::InvalidNid(_)
            | CustomerError::ValidationError(_)
            | CustomerError::NameRequired => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                message: value.to_string(),
            },
            CustomerError::DatabaseError(_) | CustomerError::Unexpected(_) => Self {
                status: StatusCode::INTERNAL_SERVER_ERROR,
                message: value.to_string(),
            },
        }
    }
}
