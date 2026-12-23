use crate::{
    camera_settings::{self, CameraSettings},
    cameras::{ActiveCamera, fig_spec_camera::FigSpecCamera},
    rpc::sorting_service::pb::{
        CloseCameraRequest, CloseCameraResponse, GetStateRequest, GetStateResponse,
        ListCamerasRequest, ListCamerasResponse, OpenCameraRequest, OpenCameraResponse,
        SetCameraSettingsRequest, SetCameraSettingsResponse,
    },
    state::{AppState, SharedState, SystemState},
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
    fn close_camera_inner(&self) -> Result<(), Status> {
        let old = {
            let mut app = self.app_state.lock();

            match app.state {
                SystemState::Streaming { .. } => {
                    return Err(Status::failed_precondition("Stop streaming first"));
                }
                SystemState::Disconnected => return Ok(()),
                SystemState::Idle { .. } => {
                    let old = std::mem::replace(&mut app.state, SystemState::Disconnected);
                    tracing::info!("state: {old} -> Disconnected");
                }
            }
        };
        drop(old);
        return Ok(());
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

        let (samples, bands) = {
            let mut state = self.app_state.lock();
            let cam = state.camera_mut()?;
            cam.size().map_err(Status::internal)?
        };

        let sorter = self.app_state.lock().sorter.clone();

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

        let mut camera = AppState::take_camera(&self.app_state)?;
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
        self.close_camera_inner()?;
        let camera_name = request.into_inner().camera_name;
        match camera_name.split_once(':') {
            Some(("test", _serial)) => {
                let mut camera = ActiveCamera::new(Box::new(TestCamera::new()));
                camera.open().map_err(Status::internal)?;
                let mut app = self.app_state.lock();
                app.state = SystemState::Idle {
                    camera,
                    name: camera_name,
                };
                tracing::info!("state: -> {}", app.state);
                Ok(Response::new(OpenCameraResponse {}))
            }
            Some(("figspec", serial)) => {
                let actor = self
                    .app_state
                    .lock()
                    .fig_spec_camera_sdk
                    .clone()
                    .ok_or_else(|| Status::failed_precondition("SDK is not available"))?;
                let mut camera =
                    ActiveCamera::new(Box::new(FigSpecCamera::new(actor, serial.to_string())));
                camera.open().map_err(Status::internal)?;
                let mut app = self.app_state.lock();
                app.state = SystemState::Idle {
                    camera,
                    name: camera_name,
                };
                tracing::info!("state: -> {}", app.state);
                Ok(Response::new(OpenCameraResponse {}))
            }
            _ => Err(Status::invalid_argument(format!(
                "Unknown camera: {camera_name}"
            ))),
        }
    }
    async fn close_camera(
        &self,
        _request: Request<CloseCameraRequest>,
    ) -> Result<Response<CloseCameraResponse>, Status> {
        self.close_camera_inner()?;
        Ok(Response::new(CloseCameraResponse {}))
    }
    async fn set_camera_settings(
        &self,
        request: Request<SetCameraSettingsRequest>,
    ) -> Result<Response<SetCameraSettingsResponse>, Status> {
        let raw = request
            .into_inner()
            .settings
            .ok_or_else(|| Status::invalid_argument("settings is required"))?;
        let new_settings = parse_camera_settings(raw)?;

        let (old_settings, actor, apply_hw) = {
            let app = self.app_state.lock();
            let actor = app
                .fig_spec_camera_sdk
                .clone()
                .ok_or_else(|| Status::failed_precondition("SDK is not available"))?;
            let apply_hw = matches!(
                &app.state,
                SystemState::Idle { name, .. } if name != "test:test"
            );
            (app.camera_settings.clone(), actor, apply_hw)
        };

        actor
            .save_camera_settings(old_settings, new_settings.clone(), apply_hw)
            .await
            .map_err(Status::internal)?;

        new_settings.save().map_err(Status::internal)?;

        self.app_state.lock().camera_settings = new_settings;

        Ok(Response::new(SetCameraSettingsResponse {}))
    }
    async fn get_state(
        &self,
        _request: Request<GetStateRequest>,
    ) -> Result<Response<GetStateResponse>, Status> {
        let app = self.app_state.lock();
        let s = &app.camera_settings;

        let camera_settings = pb::CameraSettings {
            fps: s.fps,
            exposure_us: s.exposure_us,
            gain: s.gain as u32,
            roi_start: s.roi_start,
            roi_end: s.roi_end,
        };

        Ok(Response::new(GetStateResponse {
            camera_settings: Some(camera_settings),
        }))
    }
}

fn parse_camera_settings(s: pb::CameraSettings) -> Result<CameraSettings, Status> {
    if !s.fps.is_finite() || s.fps <= 0.0 {
        return Err(Status::invalid_argument("fps must be > 0"));
    }
    if !s.exposure_us.is_finite() || s.exposure_us <= 0.0 {
        return Err(Status::invalid_argument("exposure_us must be > 0"));
    }

    let frame_period_us = 1_000_000.0 / s.fps;
    if s.exposure_us > frame_period_us {
        return Err(Status::invalid_argument(format!(
            "exposure_us ({}) > frame period ({frame_period_us:.1} us) at {} fps",
            s.exposure_us, s.fps
        )));
    }

    if s.gain > 2 {
        return Err(Status::invalid_argument("gain must be 0, 1, or 2"));
    }
    if s.roi_start < 0 || s.roi_end <= s.roi_start {
        return Err(Status::invalid_argument(
            "invalid ROI: require 0 <= roi_start < roi_end",
        ));
    }

    Ok(CameraSettings {
        fps: s.fps,
        exposure_us: s.exposure_us,
        gain: s.gain as u8,
        roi_start: s.roi_start,
        roi_end: s.roi_end,
    })
}
