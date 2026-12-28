use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use ulid::Ulid;

use buckme_common::{health_routes, http_trace_layer};
use buckme_contracts::api::customer::{CreateCustomerDto, CustomerDto, SearchCustomerQuery};

use crate::domain::error::CustomerError;
use crate::domain::model::{Customer, Email, Nid};
use crate::domain::ports::CustomerEvents;
use crate::domain::repository::CustomerRepository;
use crate::interface::http::{ApiError, Service};

impl From<Customer> for CustomerDto {
    fn from(value: Customer) -> Self {
        Self {
            id: value.id,
            name: value.name,
            email: value.email.to_string(),
            nid: value.nid.to_string(),
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

impl TryFrom<CreateCustomerDto> for crate::application::customer::CreateCustomerDto {
    type Error = CustomerError;

    fn try_from(value: CreateCustomerDto) -> Result<Self, Self::Error> {
        let nid = Nid::try_from(value.nid)?;
        let email = Email::try_from(value.email)?;

        Ok(Self {
            name: value.name.clone(),
            nid,
            email,
        })
    }
}

async fn search<R: CustomerRepository, E: CustomerEvents>(
    State(service): State<Service<R, E>>,
    Query(query): Query<SearchCustomerQuery>,
) -> Result<Json<CustomerDto>, ApiError> {
    // TODO: This should be re-implemented as a search with support for Name, NID and Email
    let customer = service.find_by_name(&query.name).await?;
    Ok(Json(customer.into()))
}

async fn find_by_id<R: CustomerRepository, E: CustomerEvents>(
    State(service): State<Service<R, E>>,
    Path(id): Path<String>,
) -> Result<Json<CustomerDto>, ApiError> {
    let id = Ulid::from_string(&id).map_err(|err| ApiError {
        status: StatusCode::UNPROCESSABLE_ENTITY,
        message: format!("The provided value is not a valid ULID. {err}"),
    })?;
    let customer = service.get(id).await?;
    Ok(Json(customer.into()))
}

async fn create_customer<R: CustomerRepository, E: CustomerEvents>(
    State(service): State<Service<R, E>>,
    Json(body): Json<CreateCustomerDto>,
) -> Result<(StatusCode, Json<CustomerDto>), ApiError> {
    let dto = crate::application::customer::CreateCustomerDto::try_from(body)?;
    let customer = service.create(dto).await?;
    Ok((StatusCode::CREATED, Json(customer.into())))
}

pub fn router<R: CustomerRepository, E: CustomerEvents>(service: Service<R, E>) -> Router {
    let api = Router::new()
        .route(
            "/customers",
            get(search::<R, E>).post(create_customer::<R, E>),
        )
        .route("/customers/{id}", get(find_by_id::<R, E>))
        .layer(http_trace_layer());

    Router::new()
        .nest("/api/v1", api)
        .merge(health_routes())
        .with_state(service)
}
