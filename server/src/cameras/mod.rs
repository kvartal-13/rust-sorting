pub mod fig_spec_camera;
pub mod test_camera;
pub trait Camera {
    fn open(&mut self) -> Result<(), String>;
    fn close(&mut self) -> Result<(), String>;
    fn next_frame(&mut self) -> Option<Vec<f32>>;
    // fn size(&self) -> Result<(usize, usize), String>;
}

pub enum ActivCamera {
    TestCamera,
    FigSpecCamera,
}
