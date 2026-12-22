use std::ops::{Deref, DerefMut};

pub mod camera_guard;
pub mod fig_spec_camera;
pub mod test_camera;
pub trait Camera {
    fn open(&mut self) -> Result<(), String>;
    fn close(&mut self) -> Result<(), String>;
    fn next_frame(&mut self) -> Option<Vec<f32>>;
    fn size(&self) -> Result<(usize, usize), String>;
}

pub struct ActiveCamera(Box<dyn Camera + Send>);

impl ActiveCamera {
    pub fn new(camera: Box<dyn Camera + Send>) -> Self {
        Self(camera)
    }
}

impl Deref for ActiveCamera {
    type Target = dyn Camera + Send;
    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl DerefMut for ActiveCamera {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut *self.0
    }
}

impl Drop for ActiveCamera {
    fn drop(&mut self) {
        let _ = self.0.close();
    }
}
