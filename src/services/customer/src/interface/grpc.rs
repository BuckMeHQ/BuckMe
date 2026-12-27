use std::sync::Arc;
use std::time::SystemTime;

use buckme_proto::customer::get_customer_request::Lookup;
use tonic::{Request, Response, Status};

use buckme_proto::customer::customer_service_server::{
    CustomerService as CustomerRpc, CustomerServiceServer,
};
use buckme_proto::customer::{
    Customer as CustomerMessage, GetCustomerRequest, GetCustomerResponse,
};
use ulid::Ulid;

use crate::application::customer::CustomerService;
use crate::domain::error::CustomerError;
use crate::domain::ports::CustomerEvents;
use crate::domain::repository::CustomerRepository;

pub struct GrpcServer<R, E> {
    service: Arc<CustomerService<R, E>>,
}

pub fn server<R: CustomerRepository, E: CustomerEvents>(
    service: Arc<CustomerService<R, E>>,
) -> CustomerServiceServer<GrpcServer<R, E>> {
    CustomerServiceServer::new(GrpcServer { service })
}

#[tonic::async_trait]
impl<R: CustomerRepository, E: CustomerEvents> CustomerRpc for GrpcServer<R, E> {
    async fn get_customer(
        &self,
        request: Request<GetCustomerRequest>,
    ) -> Result<Response<GetCustomerResponse>, Status> {
        let result = match request.into_inner().lookup {
            Some(Lookup::Id(id)) => {
                let id = Ulid::from_string(&id)
                    .map_err(|_| Status::invalid_argument("invalid customer id"))?;
                self.service.get(id).await
            }
            Some(Lookup::Nid(_)) => {
                unimplemented!()
            }
            Some(Lookup::Email(_)) => {
                unimplemented!()
            }
            None => return Err(Status::invalid_argument("id, nid or email is required")),
        };

        let customer = result.map_err(|err| match err {
            CustomerError::NotFound => Status::not_found("customer not found"),
            err => {
                tracing::error!(?err, "get_customer failed");
                Status::internal("internal error")
            }
        })?;

        Ok(Response::new(GetCustomerResponse {
            customer: Some(CustomerMessage {
                id: customer.id.to_string(),
                name: customer.name,
                email: customer.email.to_string(),
                nid: customer.nid.to_string(),
                created_at: Some(SystemTime::from(customer.created_at).into()),
                updated_at: Some(SystemTime::from(customer.updated_at).into()),
            }),
        }))
    }
}
