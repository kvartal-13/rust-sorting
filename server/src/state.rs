use std::sync::Arc;

use parking_lot::Mutex;

use crate::{
    camera_settings::CameraSettings, cameras::ActiveCamera, sdk::sorting_actor::SdkHandle,
    sorting::Sorter,
};

pub struct AppState {
    pub sorter: Arc<dyn Sorter + Send + Sync>,
    pub active_camera: Option<ActiveCamera>,
    pub fig_spec_camera_sdk: Option<SdkHandle>,
    pub camera_settings: CameraSettings,
}

pub type SharedState = Arc<Mutex<AppState>>;
