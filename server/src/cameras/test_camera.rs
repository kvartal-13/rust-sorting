use std::path::Path;

use crate::envi::EnviSpeReader;

use super::Camera;

pub struct TestCamera {
    reader: Option<EnviSpeReader>,
}
const HDR_PATH: &str = "test_data/pvc-2.0.hdr";
const SPE_PATH: &str = "test_data/pvc-2.0.spe";

impl TestCamera {
    pub fn new() -> Self {
        Self { reader: None }
    }
    pub fn size(&self) -> Result<(usize, usize, &[f32], [usize; 3]), String> {
        let reader = self.reader.as_ref().ok_or("camera not found").unwrap();
        return Ok((
            reader.header.samples,
            reader.header.bands,
            &reader.header.wavelengths,
            reader.header.default_bands.unwrap_or([44, 63, 89]),
        ));
    }
    pub fn is_available() -> bool {
        Path::new(HDR_PATH).is_file() && Path::new(SPE_PATH).is_file()
    }
}
impl Camera for TestCamera {
    fn open(&mut self) -> Result<(), String> {
        let envi_reader = EnviSpeReader::open(HDR_PATH, SPE_PATH)
            .map_err(|e| format!("Hdr reading error: {e}"))?;
        self.reader = Some(envi_reader);

        Ok(())
    }

    fn close(&mut self) -> Result<(), String> {
        self.reader = None;
        Ok(())
    }
    fn next_frame(&mut self) -> Option<Vec<f32>> {
        let reader = self.reader.as_mut()?;
        let mut frame = Vec::new();
        reader.next_frame(&mut frame).ok()?; // если возвращает Result<bool, _> — верни None при false
        Some(frame)
    }
}
