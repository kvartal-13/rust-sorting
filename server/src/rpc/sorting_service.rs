use crate::{cameras::Camera, sdk::sorting_actor::SortingHandle};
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
    sdk: SortingHandle,
}
impl MyGrpcService {
    pub fn new(sdk: SortingHandle) -> Self {
        Self {
            paused: Arc::new(AtomicBool::new(false)),
            sdk,
        }
    }
}
#[tonic::async_trait]
impl SortingService for MyGrpcService {
    type StreamFramesStream = ReceiverStream<Result<StreamFramesResponse, Status>>;
    async fn set_paused(
        &self,
        request: Request<SetPausedRequest>,
    ) -> Result<Response<SetPausedResponse>, Status> {
        self.paused
            .store(request.into_inner().paused, Ordering::Relaxed);
        Ok(Response::new(SetPausedResponse {}))
    }
    async fn stream_frames(
        &self,
        _request: Request<StreamFramesRequest>,
    ) -> Result<Response<Self::StreamFramesStream>, Status> {
        let mut read_ms = 0u128;
        let mut send_ms = 0u128;
        let t_start = std::time::Instant::now();

        let is_paused = Arc::clone(&self.paused);
        let (tx, rx) = tokio::sync::mpsc::channel(16);

        let mut camera = TestCamera::new();
        camera.open().map_err(Status::internal)?;
        let (samples, bands) = camera.size().map_err(Status::internal)?;
        let rgb_bands = (bands * 3 / 4, bands / 2, bands / 4); // любые 3 полосы по спектру
        let batch_rows = 25usize;
        let mut line_index: u64 = 0;
        tokio::task::spawn_blocking(move || {
            loop {
                if tx.is_closed() {
                    break;
                }
                if is_paused.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(20));
                    continue;
                }

                let mut rgba = Vec::with_capacity(samples * batch_rows * 4);
                let mut rows = 0u32;

                let t1 = std::time::Instant::now();
                for _ in 0..batch_rows {
                    let Some(frame) = camera.next_frame() else {
                        break;
                    };
                    line_to_rgba(&frame, samples, bands, rgb_bands, 1.0, &mut rgba);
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
                if tx.blocking_send(Ok(msg)).is_err() {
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
}
pub fn line_to_rgba(
    frame: &[f32],
    samples: usize,
    bands: usize,
    rgb_bands: (usize, usize, usize),
    max_val: f32,
    out: &mut Vec<u8>,
) {
    if bands == 0 || frame.len() < bands * samples {
        return;
    }

    let r_b = rgb_bands.0.min(bands - 1);
    let g_b = rgb_bands.1.min(bands - 1);
    let b_b = rgb_bands.2.min(bands - 1);
    let scale = 255.0 / max_val.max(1e-6);

    let to_u8 = |v: f32| (v * scale).clamp(0.0, 255.0) as u8;

    for s in 0..samples {
        out.push(to_u8(frame[r_b * samples + s]));
        out.push(to_u8(frame[g_b * samples + s]));
        out.push(to_u8(frame[b_b * samples + s]));
        out.push(255);
    }
}
