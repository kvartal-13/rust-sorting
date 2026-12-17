use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};

use crate::rpc::sorting_service::pb::{
    SetPausedRequest, SetPausedResponse, StreamFramesRequest, StreamFramesResponse,
    sorting_service_server::SortingService,
};

pub mod pb {
    tonic::include_proto!("sorting.v1");
}
#[derive(Default)]
pub struct MyGrpcService {
    paused: Arc<AtomicBool>,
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
        let is_paused = Arc::clone(&self.paused);
        let (tx, rx) = tokio::sync::mpsc::channel(4);

        let width: u32 = 640;
        let rows: u32 = 25;
        let mut line_index: u64 = 0;
        tokio::spawn(async move {
            loop {
                if tx.is_closed() {
                    break;
                }
                if is_paused.load(Ordering::Relaxed) {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                    continue;
                }
                let msg = StreamFramesResponse {
                    width,
                    rows,
                    line_index,
                    rgba: vec![128u8; (width * rows * 4) as usize],
                };
                if tx.send(Ok(msg)).await.is_err() {
                    break;
                }
                line_index += rows as u64;
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        });
        Ok(Response::new(ReceiverStream::new(rx)))
    }
}
