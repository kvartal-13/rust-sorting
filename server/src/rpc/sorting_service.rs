use crate::{
    cameras::{ActiveCamera, Camera, fig_spec_camera::FigSpecCamera},
    rpc::sorting_service::pb::{
        ListCamerasRequest, ListCamerasResponse, OpenCameraRequest, OpenCameraResponse,
    },
    state::SharedState,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};

use crate::{
    cameras::test_camera::TestCamera,
    rpc::sorting_service::pb::{
        SetPausedRequest, SetPausedResponse, StreamFramesRequest, StreamFramesResponse,
        sorting_service_server::SortingService,
    },
};

pub mod pb {
    tonic::include_proto!("sorting.v1");
}

pub struct MyGrpcService {
    paused: Arc<AtomicBool>,
    app_state: SharedState,
}
impl MyGrpcService {
    pub fn new(app_state: SharedState) -> Self {
        Self {
            paused: Arc::new(AtomicBool::new(false)),
            app_state,
        }
    }
}
#[tonic::async_trait]
impl SortingService for MyGrpcService {
    type StreamFramesStream = ReceiverStream<Result<StreamFramesResponse, Status>>;
    async fn stream_frames(
        &self,
        _request: Request<StreamFramesRequest>,
    ) -> Result<Response<Self::StreamFramesStream>, Status> {
        let mut read_ms = 0u128;
        let mut send_ms = 0u128;
        let t_start = std::time::Instant::now();

        let is_paused = Arc::clone(&self.paused);
        let (tx, rx) = tokio::sync::mpsc::channel(16);

        let mut camera = {
            let mut state = self.app_state.lock();
            state
                .active_camera
                .take()
                .ok_or_else(|| Status::failed_precondition("Camera is not opened"))?
        };
        let sorter = self.app_state.lock().sorter.clone();

        let (samples, bands) = camera.size().map_err(Status::internal)?;
        // sorter
        //     .set_camera_wavelengths(wavelengths)
        //     .await
        //     .map_err(Status::internal)?;
        // sorter
        //     .set_display(
        //         default_bands[0] as i32,
        //         default_bands[1] as i32,
        //         default_bands[2] as i32,
        //         0.08,
        //         0.08,
        //         0.08,
        //     )
        //     .await
        //     .map_err(Status::internal)?;

        let batch_rows = 25usize;
        let mut line_index: u64 = 0;
        tokio::spawn(async move {
            loop {
                if tx.is_closed() {
                    break;
                }
                if is_paused.load(Ordering::Relaxed) {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    continue;
                }

                let mut rgba = Vec::with_capacity(samples * batch_rows * 4);
                let mut rows = 0u32;

                let t1 = std::time::Instant::now();
                for _ in 0..batch_rows {
                    let Some(frame) = camera.next_frame() else {
                        break;
                    };
                    let (_labels, bgr) = match sorter.classify(frame, samples, bands).await {
                        Ok(res) => res,
                        Err(e) => {
                            eprintln!("classify error: {e}");
                            break;
                        }
                    };

                    for px in bgr.chunks_exact(3) {
                        rgba.extend_from_slice(&[px[2], px[1], px[0], 255]); // B,G,R -> R,G,B,A
                    }
                    rows += 1;
                }
                read_ms += t1.elapsed().as_millis();

                if rows == 0 {
                    break;
                }

                let msg = StreamFramesResponse {
                    width: samples as u32,
                    rows,
                    line_index,
                    rgba,
                };

                let t2 = std::time::Instant::now();
                if tx.send(Ok(msg)).await.is_err() {
                    break;
                }
                send_ms += t2.elapsed().as_millis();
                line_index += rows as u64;
                if line_index > 100 {
                    let fps = line_index as f64 / t_start.elapsed().as_secs_f64();
                    println!(
                        "speed: {fps:.0} l/s | read: {read_ms}ms | send(browser): {send_ms}ms"
                    );
                }
            }
            let _ = camera.close();
        });
        Ok(Response::new(ReceiverStream::new(rx)))
    }
    async fn set_paused(
        &self,
        request: Request<SetPausedRequest>,
    ) -> Result<Response<SetPausedResponse>, Status> {
        self.paused
            .store(request.into_inner().paused, Ordering::Relaxed);
        Ok(Response::new(SetPausedResponse {}))
    }
    async fn list_cameras(
        &self,
        _request: Request<ListCamerasRequest>,
    ) -> Result<Response<ListCamerasResponse>, Status> {
        let mut cameras = Vec::new();
        let sdk = self.app_state.lock().fig_spec_camera_sdk.clone();
        if let Some(sdk) = sdk {
            let real_cameras = FigSpecCamera::list_cameras(&sdk)
                .await
                .map_err(Status::internal)?;
            for cam in real_cameras {
                cameras.push(format!("figspec:{cam}"))
            }
        }
        if TestCamera::is_available() {
            cameras.push("test:test".to_string());
        }
        Ok(Response::new(ListCamerasResponse { cameras }))
    }
    async fn open_camera(
        &self,
        request: Request<OpenCameraRequest>,
    ) -> Result<Response<OpenCameraResponse>, Status> {
        let camera_name = request.into_inner().camera_name;
        match camera_name.split_once(':') {
            Some(("test", _serial)) => {
                let mut camera = TestCamera::new();
                camera.open().map_err(Status::internal)?;
                self.app_state.lock().active_camera = Some(ActiveCamera::new(Box::new(camera)));
                Ok(Response::new(OpenCameraResponse {}))
            }
            Some(("figspec", serial)) => {
                let sdk = self
                    .app_state
                    .lock()
                    .fig_spec_camera_sdk
                    .clone()
                    .ok_or_else(|| Status::failed_precondition("SDK is not available"))?;
                let mut camera = FigSpecCamera::new(sdk, serial.to_string());
                camera.open().map_err(Status::internal)?;
                self.app_state.lock().active_camera = Some(ActiveCamera::new(Box::new(camera)));
                Ok(Response::new(OpenCameraResponse {}))
            }
            _ => Err(Status::invalid_argument(format!(
                "Unknown camera: {camera_name}"
            ))),
        }
    }
}
