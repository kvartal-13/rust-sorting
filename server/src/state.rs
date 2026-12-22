use std::sync::Arc;

use parking_lot::Mutex;
use tonic::Status;

use crate::{
    camera_settings::CameraSettings,
    cameras::{ActiveCamera, camera_guard::CameraGuard},
    sdk::sorting_actor::SdkHandle,
    sorting::Sorter,
};
pub enum SystemState {
    Disconnected,
    Idle { camera: ActiveCamera, name: String },
    Streaming { name: String },
}
pub struct AppState {
    pub sorter: Arc<dyn Sorter + Send + Sync>,
    pub state: SystemState,
    pub fig_spec_camera_sdk: Option<SdkHandle>,
    pub camera_settings: CameraSettings,
}

pub type SharedState = Arc<Mutex<AppState>>;

impl AppState {
    pub fn camera_mut(&mut self) -> Result<&mut ActiveCamera, Status> {
        match &mut self.state {
            SystemState::Disconnected => {
                Err(Status::failed_precondition("Camera is not connected"))
            }
            SystemState::Idle { camera, .. } => Ok(camera),
            SystemState::Streaming { .. } => Err(Status::failed_precondition("Camera is busy")),
        }
    }
    pub fn take_camera(state: &SharedState) -> Result<CameraGuard, Status> {
        let mut app = state.lock();
        let camera = match std::mem::replace(&mut app.state, SystemState::Disconnected) {
            SystemState::Disconnected => {
                return Err(Status::failed_precondition("Camera is not connected"));
            }
            SystemState::Idle { camera, name } => {
                app.state = SystemState::Streaming { name };
                camera
            }
            SystemState::Streaming { name } => {
                app.state = SystemState::Streaming { name };
                return Err(Status::failed_precondition("Camera is busy"));
            }
        };
        Ok(CameraGuard::new(camera, Arc::clone(state)))
    }
    pub fn return_camera(&mut self, camera: ActiveCamera) {
        match std::mem::replace(&mut self.state, SystemState::Disconnected) {
            SystemState::Streaming { name } => {
                self.state = SystemState::Idle { camera, name };
                tracing::info!("state: Streaming -> {}", self.state);
            }
            other => self.state = other,
        }
    }
}

impl std::fmt::Display for SystemState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SystemState::Disconnected => write!(f, "Disconnected"),
            SystemState::Idle { name, .. } => write!(f, "Idle({name})"),
            SystemState::Streaming { name } => write!(f, "Streaming({name})"),
        }
    }
}
