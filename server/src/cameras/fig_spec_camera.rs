use crate::sdk::sorting_actor::SdkHandle;

use super::Camera;

pub struct FigSpecCamera {
    sdk: SdkHandle,
    serial: String,
}

impl FigSpecCamera {
    pub fn new(sdk: SdkHandle, serial: String) -> Self {
        Self { sdk, serial }
    }
    pub async fn list_cameras(sdk: &SdkHandle) -> Result<Vec<String>, String> {
        sdk.list_cameras().await
    }
}
impl Camera for FigSpecCamera {
    fn open(&mut self) -> Result<(), String> {
        Err("Реальная камера пока не подключена".into())
    }
    fn close(&mut self) -> Result<(), String> {
        Err("Реальная камера пока не подключена".into())
    }
    fn next_frame(&mut self) -> Option<Vec<f32>> {
        None
    }
    fn size(&self) -> Result<(usize, usize), String> {
        Err("Реальная камера пока не подключена".into())
    }
}
