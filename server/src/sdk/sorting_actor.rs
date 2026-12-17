use crate::sdk::FigSpecSdk;
use std::thread;
use tokio::sync::oneshot;
const DLL_PATH: &str = "fig_spec_sdk/no_camera/FigSpec.Sorting.C.dll";
enum SortingCommand {
    LoadModel {
        path: String,
        reply: oneshot::Sender<Result<(), String>>,
    },
    Classify {
        frame: Vec<f32>,
        samples: usize,
        bands: usize,
        reply: oneshot::Sender<Result<(Vec<u8>, Vec<u8>), String>>,
    },
    Shutdown,
}
#[derive(Clone)]
pub struct SortingHandle {
    tx: tokio::sync::mpsc::Sender<SortingCommand>,
}
impl SortingHandle {
    pub async fn load_model(&self, path: String) -> Result<(), String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let cmd = SortingCommand::LoadModel {
            path,
            reply: reply_tx,
        };
        if self.tx.send(cmd).await.is_err() {
            return Err("SDK actor stopped".to_string());
        }
        reply_rx
            .await
            .map_err(|_| "SDK actor dropped reply".to_string())?
    }
    pub async fn classify(
        &self,
        frame: Vec<f32>,
        samples: usize,
        bands: usize,
    ) -> Result<(Vec<u8>, Vec<u8>), String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let cmd = SortingCommand::Classify {
            frame,
            samples,
            bands,
            reply: reply_tx,
        };

        if self.tx.send(cmd).await.is_err() {
            return Err("SDK actor stopped".to_string());
        }

        reply_rx
            .await
            .map_err(|_| "SDK actor dropped reply".to_string())?
    }

    pub async fn shutdown(&self) {
        self.tx.send(SortingCommand::Shutdown).await;
    }
}
pub fn spawn_sorting_actor(
    dll_path: String,
) -> Result<(SortingHandle, std::thread::JoinHandle<()>), Box<dyn std::error::Error>> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<SortingCommand>(128);

    let join_handle = thread::spawn(move || {
        let sdk = FigSpecSdk::load(&dll_path).expect("Не удалось загрузить DLL");
        sdk.init().expect("Не удалось инициализировать SDK");

        while let Some(cmd) = rx.blocking_recv() {
            match cmd {
                SortingCommand::LoadModel { path, reply } => {
                    let res = sdk.load_model(&path).map_err(|e| e.to_string());
                    reply.send(res);
                }
                SortingCommand::Classify {
                    frame,
                    samples,
                    bands,
                    reply,
                } => {
                    let mut labels = vec![0u8; samples];
                    let mut bgr = vec![0u8; samples * 3];
                    let res = sdk
                        .classify_frame_bgr(&frame, samples, bands, &mut labels, &mut bgr)
                        .map(|()| (labels, bgr));

                    let _ = reply.send(res);
                }
                SortingCommand::Shutdown => {
                    break;
                }
            }
        }
        sdk.shutdown();
    });
    Ok((SortingHandle { tx }, join_handle))
}
