use std::ops::{Deref, DerefMut};

use tonic::Status;

use crate::{cameras::ActiveCamera, state::SharedState};

pub struct CameraGuard {
    camera: Option<ActiveCamera>,
    state: SharedState,
}

impl CameraGuard {
    pub fn new(camera: ActiveCamera, state: SharedState) -> Self {
        Self {
            camera: Some(camera),
            state,
        }
    }
}

// Чтобы вызывать camera.next_frame() напрямую, не залезая внутрь структуры
impl Deref for CameraGuard {
    type Target = ActiveCamera;
    fn deref(&self) -> &Self::Target {
        self.camera.as_ref().unwrap()
    }
}

impl DerefMut for CameraGuard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.camera.as_mut().unwrap()
    }
}

impl Drop for CameraGuard {
    fn drop(&mut self) {
        if let Some(cam) = self.camera.take() {
            self.state.lock().return_camera(cam);
        }
    }
}
