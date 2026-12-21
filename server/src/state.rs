use std::sync::Arc;

use parking_lot::Mutex;

use crate::{cameras::ActivCamera, sorting::Sorter};

pub struct AppState {
    pub sorter: Arc<dyn Sorter + Send + Sync>,
    pub active_camera: Option<ActivCamera>,
}

pub type SharedState = Arc<Mutex<AppState>>;
