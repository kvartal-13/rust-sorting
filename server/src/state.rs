use std::sync::Arc;

use parking_lot::Mutex;

use crate::{camera_settings::CameraSettings, cameras::ActivCamera, sorting::Sorter};

pub struct AppState {
    pub sorter: Arc<dyn Sorter + Send + Sync>,
    pub active_camera: Option<ActivCamera>,
    pub camera_settings: CameraSettings,
}

pub type SharedState = Arc<Mutex<AppState>>;
