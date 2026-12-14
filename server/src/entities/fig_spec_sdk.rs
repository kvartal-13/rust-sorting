use libloading::Library;
use std::ffi::{c_char, c_int};

type FsSortingInit = unsafe extern "C" fn() -> c_int;
type FsSortingShutdown = unsafe extern "C" fn();
type FsSortingVersion = unsafe extern "C" fn(*mut c_char, c_int) -> c_int;
type FsSortingLastError = unsafe extern "C" fn(*mut c_char, c_int) -> c_int;
type FsSortingCameraAvailable = unsafe extern "C" fn() -> c_int;
pub struct FigSpecSdk {
    fs_init: FsSortingInit,
    fs_shutdown: FsSortingShutdown,
    fs_version: FsSortingVersion,
    fs_last_error: FsSortingLastError,
    fs_camera_available: FsSortingCameraAvailable,
    _lib: libloading::Library,
}
impl FigSpecSdk {
    pub fn load(dll_path: &str) -> Result<FigSpecSdk, libloading::Error> {
        #[cfg(windows)]
        let lib: Library = unsafe {
            libloading::os::windows::Library::load_with_flags(dll_path, 0x00000008)?.into()
        };

        #[cfg(not(windows))]
        let lib = unsafe { Library::new(dll_path)? };
        let (fs_init, fs_shutdown, fs_version, fs_last_error, fs_camera_available) = unsafe {
            (
                *lib.get::<FsSortingInit>(c"fs_sorting_init")?,
                *lib.get(c"fs_sorting_shutdown")?,
                *lib.get(c"fs_sorting_version")?,
                *lib.get(c"fs_sorting_last_error")?,
                *lib.get(c"fs_sorting_camera_available")?,
            )
        };
        Ok(FigSpecSdk {
            fs_init,
            fs_shutdown,
            fs_version,
            fs_last_error,
            fs_camera_available,
            _lib: lib,
        })
    }
}
