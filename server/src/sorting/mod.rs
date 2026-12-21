use crate::sdk::sorting_actor::SdkHandle;

#[tonic::async_trait]
pub trait Sorter {
    async fn load_model(&self, path: String) -> Result<(), String>;
    async fn load_calibration(
        &self,
        white_path: String,
        black_path: Option<String>,
    ) -> Result<(), String>;
    async fn classify(
        &self,
        frame: Vec<f32>,
        samples: usize,
        bands: usize,
    ) -> Result<(Vec<u8>, Vec<u8>), String>;
    async fn set_display(
        &self,
        img_r: i32,
        img_g: i32,
        img_b: i32,
        thr_r: f32,
        thr_g: f32,
        thr_b: f32,
    ) -> Result<(), String>;
    async fn set_camera_wavelengths(&self, wavelengths: &[f32]) -> Result<(), String>;
}

pub struct FigSpecSorter {
    sdk: SdkHandle,
}

impl FigSpecSorter {
    pub fn new(sdk: SdkHandle) -> Self {
        Self { sdk }
    }
}
#[tonic::async_trait]
impl Sorter for FigSpecSorter {
    async fn load_model(&self, path: String) -> Result<(), String> {
        self.sdk.load_model(path).await
    }
    async fn load_calibration(
        &self,
        white_path: String,
        black_path: Option<String>,
    ) -> Result<(), String> {
        self.sdk.load_calibration(white_path, black_path).await
    }
    async fn classify(
        &self,
        frame: Vec<f32>,
        samples: usize,
        bands: usize,
    ) -> Result<(Vec<u8>, Vec<u8>), String> {
        self.sdk.classify(frame, samples, bands).await
    }
    async fn set_display(
        &self,
        img_r: i32,
        img_g: i32,
        img_b: i32,
        thr_r: f32,
        thr_g: f32,
        thr_b: f32,
    ) -> Result<(), String> {
        self.sdk
            .set_display(img_r, img_g, img_b, thr_r, thr_g, thr_b)
            .await
    }
    async fn set_camera_wavelengths(&self, wavelengths: &[f32]) -> Result<(), String> {
        self.sdk.set_camera_wavelengths(wavelengths).await
    }
}
