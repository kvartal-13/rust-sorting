use crate::{
    camera_settings::CameraSettings,
    sdk::{self, FigSpecSdk},
};
use std::thread;
use tokio::sync::oneshot;

enum SortingCommand {
    LoadModel {
        path: String,
        reply: oneshot::Sender<Result<(), String>>,
    },
    ListCameras {
        reply: oneshot::Sender<Result<Vec<String>, String>>,
    },
    LoadCalibration {
        white_calib_path: String,
        black_calib_path: Option<String>,
        reply: oneshot::Sender<Result<(), String>>,
    },
    SetCameraWavelengths {
        wavelengths: Vec<f32>,
        reply: oneshot::Sender<Result<(), String>>,
    },
    SetDisplay {
        img_r: i32,
        img_g: i32,
        img_b: i32,
        thr_r: f32,
        thr_g: f32,
        thr_b: f32,
        reply: oneshot::Sender<Result<(), String>>,
    },
    Classify {
        frame: Vec<f32>,
        samples: usize,
        bands: usize,
        reply: oneshot::Sender<Result<(Vec<u8>, Vec<u8>), String>>,
    },
    Shutdown,
    ApplyCameraSettings {
        old: CameraSettings,
        new: CameraSettings,
        apply_hw: bool,
        reply: oneshot::Sender<Result<(), String>>,
    },
}
#[derive(Clone)]
pub struct SdkHandle {
    tx: tokio::sync::mpsc::Sender<SortingCommand>,
}
impl SdkHandle {
    pub async fn load_model(&self, path: String) -> Result<(), String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let cmd = SortingCommand::LoadModel {
            path,
            reply: reply_tx,
        };
        self.tx.send(cmd).await.map_err(|msg| msg.to_string())?;
        reply_rx
            .await
            .map_err(|_| "SDK actor dropped reply".to_string())?
    }
    pub async fn list_cameras(&self) -> Result<Vec<String>, String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let cmd = SortingCommand::ListCameras { reply: reply_tx };

        self.tx.send(cmd).await.map_err(|msg| msg.to_string())?;
        reply_rx
            .await
            .map_err(|_| "SDK actor dropped reply".to_string())?
    }
    pub async fn load_calibration(
        &self,
        white_path: String,
        black_path: Option<String>,
    ) -> Result<(), String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let cmd = SortingCommand::LoadCalibration {
            white_calib_path: white_path,
            black_calib_path: black_path,
            reply: reply_tx,
        };

        self.tx.send(cmd).await.map_err(|msg| msg.to_string())?;

        reply_rx
            .await
            .map_err(|_| "SDK actor dropped reply".to_string())?
    }
    pub async fn set_camera_wavelengths(&self, wavelengths: &[f32]) -> Result<(), String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let cmd = SortingCommand::SetCameraWavelengths {
            wavelengths: wavelengths.to_vec(),
            reply: reply_tx,
        };
        self.tx.send(cmd).await.map_err(|e| e.to_string())?;

        reply_rx
            .await
            .map_err(|_| "SDK actor dropped reply".to_string())?
    }
    pub async fn set_display(
        &self,
        img_r: i32,
        img_g: i32,
        img_b: i32,
        thr_r: f32,
        thr_g: f32,
        thr_b: f32,
    ) -> Result<(), String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let cmd = SortingCommand::SetDisplay {
            img_r,
            img_g,
            img_b,
            thr_r,
            thr_g,
            thr_b,
            reply: reply_tx,
        };

        self.tx.send(cmd).await.map_err(|e| e.to_string())?;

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
    pub async fn save_camera_settings(
        &self,
        old: CameraSettings,
        new: CameraSettings,
        apply_hw: bool,
    ) -> Result<(), String> {
        let (reply_tx, reply_rx) = oneshot::channel();
        let cmd = SortingCommand::ApplyCameraSettings {
            old,
            new,
            apply_hw,
            reply: reply_tx,
        };
        if self.tx.send(cmd).await.is_err() {
            return Err("SDK actor stopped".to_string());
        }

        reply_rx
            .await
            .map_err(|_| "SDK actor dropped reply".to_string())?
    }
}
pub fn spawn_sorting_actor(dll_path: String) -> (SdkHandle, std::thread::JoinHandle<()>) {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<SortingCommand>(128);

    let join_handle = thread::spawn(move || {
        let sdk = FigSpecSdk::load(&dll_path).expect("Не удалось загрузить DLL");
        sdk.init().expect("Не удалось инициализировать SDK");

        while let Some(cmd) = rx.blocking_recv() {
            match cmd {
                SortingCommand::LoadModel { path, reply } => {
                    let res = sdk.load_model(&path).map_err(|e| e.to_string());
                    let _ = reply.send(res);
                }
                SortingCommand::ListCameras { reply } => {
                    let res = sdk.list_cameras("");
                    let _ = reply.send(res);
                }
                SortingCommand::LoadCalibration {
                    white_calib_path,
                    black_calib_path,
                    reply,
                } => {
                    let res = sdk.load_calibration(&white_calib_path, black_calib_path.as_deref());
                    let _ = reply.send(res);
                }
                SortingCommand::SetCameraWavelengths { wavelengths, reply } => {
                    let res = sdk.set_camera_wavelengths(&wavelengths);
                    let _ = reply.send(res);
                }
                SortingCommand::SetDisplay {
                    img_r,
                    img_g,
                    img_b,
                    thr_r,
                    thr_g,
                    thr_b,
                    reply,
                } => {
                    let res = sdk.set_display(img_r, img_g, img_b, thr_r, thr_g, thr_b);

                    let _ = reply.send(res);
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
                SortingCommand::ApplyCameraSettings {
                    old,
                    new,
                    apply_hw,
                    reply,
                } => {
                    let res = sdk::utils::apply_to_sdk(&sdk, &old, &new, apply_hw);
                    if res.is_err() {
                        sdk::utils::rollback_sdk(&sdk, &new, &old, apply_hw);
                    }
                    let _ = reply.send(res);
                }
            }
        }
        sdk.shutdown();
    });
    (SdkHandle { tx }, join_handle)
}
