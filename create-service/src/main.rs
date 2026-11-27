use tonic::{transport::Server, Request, Response, Status};

pub mod hotel {
    tonic::include_proto!("hotel");
}

use hotel::create_service_server::{CreateService, CreateServiceServer};
use hotel::{CreateReservationRequest, CreateReservationResponse};

#[derive(Default)]
pub struct CreateSvc;

#[tonic::async_trait]
impl CreateService for CreateSvc {
    async fn create_reservation(
        &self,
        _request: Request<CreateReservationRequest>,
    ) -> Result<Response<CreateReservationResponse>, Status> {
        Err(Status::unimplemented("create service skeleton"))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = std::env::var("GRPC_PORT").unwrap_or_else(|_| "50051".to_string());
    let addr = format!("0.0.0.0:{}", port).parse()?;
    println!("create-service skeleton listening on {}", addr);
    Server::builder()
        .add_service(CreateServiceServer::new(CreateSvc::default()))
        .serve(addr)
        .await?;
    Ok(())
}
