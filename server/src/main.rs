mod camera_settings;
mod cameras;
mod envi;
mod rpc;
mod sdk;
mod sorting;
use http::HeaderName;
use parking_lot::Mutex;

mod state;
use crate::rpc::logger::{self, grpc_trace_layer};
use crate::sdk::sorting_actor::spawn_sorting_actor;
use crate::{
    camera_settings::CameraSettings,
    rpc::sorting_service::{MyGrpcService, pb::sorting_service_server::SortingServiceServer},
    sorting::FigSpecSorter,
    state::AppState,
};
use std::{net::SocketAddr, sync::Arc};
use tonic::transport::Server;
use tower_http::cors::{Any, CorsLayer};

const DLL_PATH: &str = "fig_spec_sdk/no_camera/FigSpec.Sorting.C.dll";
const WHITE_CALIBRATION_PATH: &str = "test_data/Temp.figspecwhite";
const BLACK_CALIBRATION_PATH: &str = "test_data/Temp.figspecblack";
const MODEL_PATH: &str = "test_data/2.0-20261123_121607.fsmodel";
const CAMERA_SETTINGS_PATH: &str = "./";
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    logger::init();

    let (sdk_handle, sdk_thread) = spawn_sorting_actor(DLL_PATH.to_string());
    let sorter = FigSpecSorter::new(sdk_handle.clone());
    let camera_settings = CameraSettings::load(CAMERA_SETTINGS_PATH.to_string())?;
    let state = Arc::new(Mutex::new(AppState {
        sorter: Arc::new(sorter),
        state: state::SystemState::Disconnected,
        fig_spec_camera_sdk: Some(sdk_handle.clone()),
        camera_settings,
    }));
    sdk_handle.load_model(MODEL_PATH.to_string()).await?;

    let service = MyGrpcService::new(state);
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
        .layer(logger::grpc_trace_layer())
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
