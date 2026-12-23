use super::ffi_types::*;
use libloading::Library;
use std::ffi::{CString, c_char, c_int};
use std::sync::atomic::{AtomicU64, Ordering};

static MODEL_TMP_ID: AtomicU64 = AtomicU64::new(0);

pub struct FigSpecSdk {
    fs_init: FsSortingInit,
    fs_shutdown: FsSortingShutdown,
    fs_version: FsSortingVersion,
    fs_last_error: FsSortingLastError,
    fs_camera_available: FsCameraAvailable,
    fs_load_model: FsSortingLoadModel,
    fs_load_calibration: FsSortingLoadCalibration,
    fs_set_camera_wavelengths: FsSortingSetCameraWavelengths,
    fs_set_display: FsSortingSetDisplay,
    fs_classify_frame_bgr: FsSortingClassifyFrameBgr,
    fs_camera_search: FsCameraSearch,
    fs_camera_serial_number: FsCameraSerialNumber,
    fs_set_sample_range: FsSortingSetSampleRange,
    fs_camera_set_frame_rate: FsCameraSetFrameRate,
    fs_camera_set_exposure_time: FsCameraSetExposureTime,
    fs_camera_set_gain: FsCameraSetGain,
    _lib: Library,
}
impl FigSpecSdk {
    pub fn load(dll_path: &str) -> Result<FigSpecSdk, libloading::Error> {
        #[cfg(windows)]
        let lib: Library = unsafe {
            libloading::os::windows::Library::load_with_flags(dll_path, 0x00000008)?.into()
        };

        #[cfg(not(windows))]
        let lib = unsafe { Library::new(dll_path)? };
        let (
            fs_init,
            fs_shutdown,
            fs_version,
            fs_last_error,
            fs_camera_available,
            fs_load_model,
            fs_load_calibration,
            fs_set_camera_wavelengths,
            fs_set_display,
            fs_classify_frame_bgr,
            fs_camera_search,
            fs_camera_serial_number,
            fs_set_sample_range,
            fs_camera_set_frame_rate,
            fs_camera_set_exposure_time,
            fs_camera_set_gain,
        ) = unsafe {
            (
                *lib.get::<FsSortingInit>(c"fs_sorting_init")?,
                *lib.get(c"fs_sorting_shutdown")?,
                *lib.get(c"fs_sorting_version")?,
                *lib.get(c"fs_sorting_last_error")?,
                *lib.get(c"fs_sorting_camera_available")?,
                *lib.get(c"fs_sorting_load_model")?,
                *lib.get(c"fs_sorting_load_calibration")?,
                *lib.get(c"fs_sorting_set_camera_wavelengths")?,
                *lib.get(c"fs_sorting_set_display")?,
                *lib.get(c"fs_sorting_classify_frame_bgr")?,
                *lib.get(c"fs_sorting_camera_search")?,
                *lib.get(c"fs_sorting_camera_serial_number")?,
                *lib.get(c"fs_sorting_set_sample_range")?,
                *lib.get(c"fs_sorting_camera_set_frame_rate")?,
                *lib.get(c"fs_sorting_camera_set_exposure_time")?,
                *lib.get(c"fs_sorting_camera_set_gain")?,
            )
        };
        Ok(FigSpecSdk {
            fs_init,
            fs_shutdown,
            fs_version,
            fs_last_error,
            fs_camera_available,
            fs_load_calibration,
            fs_load_model,
            fs_set_camera_wavelengths,
            fs_set_display,
            fs_classify_frame_bgr,
            fs_camera_search,
            fs_camera_serial_number,
            fs_set_sample_range,
            fs_camera_set_frame_rate,
            fs_camera_set_exposure_time,
            fs_camera_set_gain,
            _lib: lib,
        })
    }
    pub fn camera_available(&self) -> bool {
        unsafe { (self.fs_camera_available)() == 1 }
    }
    pub fn last_error(&self) -> String {
        let mut buf = [0u8; 1024];
        unsafe {
            (self.fs_last_error)(buf.as_mut_ptr() as *mut c_char, buf.len() as c_int);
        };
        read_c_string(&buf)
    }
    pub fn init(&self) -> Result<(), String> {
        let code = unsafe { (self.fs_init)() };
        if code == 0 {
            Ok(())
        } else {
            Err(self.last_error())
        }
    }

    pub fn version(&self) -> String {
        let mut buf = [0u8; 256];
        unsafe {
            (self.fs_version)(buf.as_mut_ptr() as *mut c_char, buf.len() as c_int);
        };
        read_c_string(&buf)
    }
    pub fn shutdown(&self) {
        unsafe { (self.fs_shutdown)() }
    }
    pub fn load_model(&self, model_path: &str) -> Result<(), String> {
        let Ok(source) = std::fs::read_to_string(model_path) else {
            // Let the native loader return its original error for unreadable paths.
            return self.load_model_file(model_path);
        };
        let normalized = normalize_model_json(&source);
        if normalized == source {
            return self.load_model_file(model_path);
        }

        let id = MODEL_TMP_ID.fetch_add(1, Ordering::Relaxed);
        let tmp_path = std::env::temp_dir().join(format!(
            "figspec-sorting-model-{}-{id}.fsmodel",
            std::process::id()
        ));
        std::fs::write(&tmp_path, normalized)
            .map_err(|e| format!("Не удалось записать нормализованную модель: {e}"))?;
        let tmp_path_str = tmp_path.to_string_lossy().into_owned();
        let result = self.load_model_file(&tmp_path_str);
        let _ = std::fs::remove_file(&tmp_path);
        result
    }
    fn load_model_file(&self, model_path: &str) -> Result<(), String> {
        let c_path = CString::new(model_path).map_err(|e| e.to_string())?;
        let mut err_buf = [0u8; 1024];

        let code = unsafe {
            (self.fs_load_model)(
                c_path.as_ptr(),
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len() as c_int,
            )
        };

        if code == 0 {
            Ok(())
        } else {
            let msg = read_c_string(&err_buf);
            Err(msg)
        }
    }
    pub fn load_calibration(
        &self,
        white_path: &str,
        black_path: Option<&str>,
    ) -> Result<(), String> {
        let c_white_path = CString::new(white_path).map_err(|e| e.to_string())?;
        let mut err_buf = [0u8; 1024];
        let c_black = match black_path {
            Some(p) => Some(CString::new(p).map_err(|e| e.to_string())?),
            None => None,
        };
        let black_ptr = match &c_black {
            Some(s) => s.as_ptr(),
            None => std::ptr::null(),
        };
        let code = unsafe {
            (self.fs_load_calibration)(
                c_white_path.as_ptr(),
                black_ptr,
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len() as c_int,
            )
        };
        if code == 0 {
            Ok(())
        } else {
            let msg = read_c_string(&err_buf);
            Err(msg)
        }
    }
    pub fn set_camera_wavelengths(&self, wavelengths: &[f32]) -> Result<(), String> {
        let mut err_buf = [0u8; 1024];
        let code = unsafe {
            (self.fs_set_camera_wavelengths)(
                wavelengths.as_ptr(),
                wavelengths.len() as c_int,
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len() as c_int,
            )
        };
        if code == 0 {
            Ok(())
        } else {
            Err(read_c_string(&err_buf))
        }
    }
    pub fn set_display(
        &self,
        img_r: i32,
        img_g: i32,
        img_b: i32,
        thr_r: f32,
        thr_g: f32,
        thr_b: f32,
    ) -> Result<(), String> {
        let mut err_buf = [0u8; 1024];
        let code = unsafe {
            (self.fs_set_display)(
                img_r,
                img_g,
                img_b,
                thr_r,
                thr_g,
                thr_b,
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len() as c_int,
            )
        };
        if code == 0 {
            Ok(())
        } else {
            Err(read_c_string(&err_buf))
        }
    }
    pub fn classify_frame_bgr(
        &self,
        frame: &[f32],
        samples: usize,
        bands: usize,
        out_labels: &mut [u8],
        out_bgr: &mut [u8],
    ) -> Result<(), String> {
        if frame.len() < samples * bands {
            return Err(format!(
                "Буфер кадра слишком мал: получено {}, нужно {}",
                frame.len(),
                samples * bands
            ));
        }

        let code = unsafe {
            (self.fs_classify_frame_bgr)(
                frame.as_ptr(),
                samples as c_int,
                bands as c_int,
                out_labels.as_mut_ptr(),
                out_labels.len() as c_int,
                out_bgr.as_mut_ptr(),
                out_bgr.len() as c_int,
            )
        };

        if code == 0 {
            Ok(())
        } else {
            Err(format!("code={code}, err={}", self.last_error()))
        }
    }
    pub fn list_cameras(&self, inf_dir: &str) -> Result<Vec<String>, String> {
        if !self.camera_available() {
            return Ok(Vec::new());
        }
        let inf_dir_c = CString::new(inf_dir).map_err(|e| e.to_string())?;
        let mut err_buf = [0u8; 1024];
        let cameras = unsafe {
            (self.fs_camera_search)(
                inf_dir_c.as_ptr(),
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len() as c_int,
            )
        };
        if cameras < 0 {
            return Err(read_c_string(&err_buf));
        }
        let mut cameras_serials: Vec<String> = Vec::new();
        for index in 0..cameras {
            let mut buf = [0u8; 256];
            unsafe {
                (self.fs_camera_serial_number)(
                    index,
                    buf.as_mut_ptr() as *mut c_char,
                    buf.len() as c_int,
                )
            };
            cameras_serials.push(read_c_string(&buf));
        }
        Ok(cameras_serials)
    }
    pub fn set_sample_range(&self, start_index: i32, end_index: i32) -> Result<(), String> {
        let mut err_buf = [0u8; 1024];
        let code = unsafe {
            (self.fs_set_sample_range)(
                start_index as c_int,
                end_index as c_int,
                err_buf.as_mut_ptr() as *mut c_char,
                err_buf.len() as c_int,
            )
        };
        if code == 0 {
            Ok(())
        } else {
            Err(read_c_string(&err_buf))
        }
    }

    pub fn camera_set_frame_rate(&self, fps: f32) -> Result<(), String> {
        let code = unsafe { (self.fs_camera_set_frame_rate)(fps) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.last_error())
        }
    }

    pub fn camera_set_exposure_time(&self, micro_seconds: f32) -> Result<(), String> {
        let code = unsafe { (self.fs_camera_set_exposure_time)(micro_seconds) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.last_error())
        }
    }

    pub fn camera_set_gain(&self, gain: f32) -> Result<(), String> {
        let code = unsafe { (self.fs_camera_set_gain)(gain) };
        if code == 0 {
            Ok(())
        } else {
            Err(self.last_error())
        }
    }
}
impl Drop for FigSpecSdk {
    fn drop(&mut self) {
        self.shutdown()
    }
}

fn read_c_string(buf: &[u8]) -> String {
    unsafe {
        std::ffi::CStr::from_ptr(buf.as_ptr() as *const c_char)
            .to_string_lossy()
            .into_owned()
    }
}

// DLL ищет ключи модели с точным регистром: "Plss" и PascalCase-поля внутри.
// Экспортированные модели содержат "plss" и lowerCamelCase-поля, поэтому
// переименовываем только ключи JSON, не затрагивая строковые значения.
fn normalize_model_json(json: &str) -> String {
    let bytes = json.as_bytes();
    let mut out = String::with_capacity(json.len());
    let mut copied = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] != b'"' {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i = (i + 2).min(bytes.len()),
                b'"' => {
                    i += 1;
                    break;
                }
                _ => i += 1,
            }
        }
        let mut after = i;
        while after < bytes.len() && bytes[after].is_ascii_whitespace() {
            after += 1;
        }
        if after >= bytes.len() || bytes[after] != b':' {
            continue;
        }

        let key = &json[start + 1..i - 1];
        let renamed = match key {
            "plss" => "Plss",
            "classid" => "ClassId",
            "threshold" => "Threshold",
            "color" => "Color",
            "selectIndex" => "SelectIndex",
            _ => continue,
        };
        out.push_str(&json[copied..start]);
        out.push('"');
        out.push_str(renamed);
        out.push('"');
        copied = i;
    }
    out.push_str(&json[copied..]);
    out
}
