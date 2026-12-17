mod cameras;
mod envi;
mod rpc;
mod sdk;

use envi::EnviSpeReader;
use http::HeaderName;
use rpc::sorting_service::pb::sorting_service_server::SortingServiceServer;
use std::net::SocketAddr;
use tonic::transport::Server;
use tower_http::cors::{Any, CorsLayer};

use crate::rpc::sorting_service::MyGrpcService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");
    // let hdr = EnviHeader::from_file(HDR_PATH).expect("ошибка чтения hdr");
    // println!("{:#?}", hdr);

    let addr: SocketAddr = "127.0.0.1:50051".parse()?;
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_headers(Any)
        .allow_methods(Any)
        .expose_headers([
            HeaderName::from_static("grpc-status"),
            HeaderName::from_static("grpc-message"),
            HeaderName::from_static("grpc-status-details-bin"),
        ]);
    println!("Server is listening at {}", addr);
    Server::builder()
        .accept_http1(true)
        .layer(cors)
        .layer(tonic_web::GrpcWebLayer::new())
        .add_service(SortingServiceServer::new(MyGrpcService::default()))
        .serve(addr)
        .await?;

    Ok(())
}
