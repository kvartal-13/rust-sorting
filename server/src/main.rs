mod cameras;
mod envi;
mod rpc;
mod sdk;

use http::HeaderName;
use rpc::sorting_service::pb::sorting_service_server::SortingServiceServer;
use std::net::SocketAddr;
use tonic::transport::Server;
use tower_http::cors::{Any, CorsLayer};

use crate::{rpc::sorting_service::MyGrpcService, sdk::sorting_actor::spawn_sorting_actor};
const DLL_PATH: &str = "fig_spec_sdk/no_camera/FigSpec.Sorting.C.dll";
const WHITE_CALIBRATION_PATH: &str = "test_data/Temp.figspecwhite";
const BLACK_CALIBRATION_PATH: &str = "test_data/Temp.figspecblack";
const MODEL_PATH: &str = "test_data/2.0-20261123_121607.fsmodel";
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (sdk_handle, sdk_thread) = spawn_sorting_actor(DLL_PATH.to_string());
    // sdk_handle
    //     .load_calibration(
    //         WHITE_CALIBRATION_PATH.to_string(),
    //         Some(BLACK_CALIBRATION_PATH.to_string()),
    //     ) // или None, если чёрного файла нет
    //     .await?;
    // println!("Калибровка успешно загружена!");
    sdk_handle.load_model(MODEL_PATH.to_string()).await?;
    let service = MyGrpcService::new(sdk_handle.clone());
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
        .add_service(SortingServiceServer::new(service))
        .serve_with_shutdown(addr, async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    sdk_handle.shutdown().await;
    let _ = sdk_thread.join();
    Ok(())
}
