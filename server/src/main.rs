mod envi;
mod rpc;
mod sdk;

use envi::EnviSpeReader;
use http::HeaderName;
use rpc::sorting_service::pb::sorting_service_server::SortingServiceServer;
use std::net::SocketAddr;
use tonic::transport::Server;
use tower_http::cors::{Any, CorsLayer};

use crate::rpc::sorting_service::{MyGrpcService, pb::sorting_service_server::SortingService};

const HDR_PATH: &str = "test_data/pvc-2.0.hdr";
const SPE_PATH: &str = "test_data/pvc-2.0.spe";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");
    // let hdr = EnviHeader::from_file(HDR_PATH).expect("ошибка чтения hdr");
    // println!("{:#?}", hdr);
    let mut envi_reader = EnviSpeReader::open(HDR_PATH, SPE_PATH).expect("ошибка чтения hdr");
    let mut frame: Vec<f32> = Vec::new();
    envi_reader
        .next_frame(&mut frame)
        .expect("ошибка чтения spe");
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;

    for &v in &frame {
        min = min.min(v);
        max = max.max(v);
    }
    println!("len: {}, min: {}, max: {}", frame.len(), min, max);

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
