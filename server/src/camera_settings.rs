use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraSettings {
    pub fps: f32,
    pub exposure_us: f32,
    pub gain: u8,
}
impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            fps: 100.0,
            exposure_us: 60.0,
            gain: 0,
        }
    }
}
impl CameraSettings {
    pub fn load(path: String) -> Result<Self, String> {
        match std::fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content)
                .map_err(|e| format!("Camera settings parsing error: {e}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let defaults = Self::default();
                let _ = defaults.save(path); // сразу создаём файл с дефолтами
                Ok(defaults)
            }
            Err(e) => Err(format!("Camera setting reading error: {e}")),
        }
    }

    pub fn save(&self, path: String) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Camera settings serialize error: {e}"))?;
        std::fs::write(path, json).map_err(|e| format!("Camera setting write to disk error: {e}"))
    }
}
