use super::ffi_types::*;
use libloading::Library;
use std::ffi::{CString, c_char, c_int};

pub struct FigSpecSdk {
    fs_init: FsSortingInit,
    fs_shutdown: FsSortingShutdown,
    fs_version: FsSortingVersion,
    fs_last_error: FsSortingLastError,
    fs_camera_available: FsSortingCameraAvailable,
    fs_load_model: FsSortingLoadModel,
    fs_load_calibration: FsSortingLoadCalibration,
    fs_set_camera_wavelengths: FsSortingSetCameraWavelengths,
    fs_set_display: FsSortingSetDisplay,
    fs_classify_frame_bgr: FsSortingClassifyFrameBgr,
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
        println!(
            "classify: frame.len()={}, samples={}, bands={}, ",
            frame.len(),
            samples,
            bands,
        );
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
