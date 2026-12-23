use std::ffi::{c_char, c_int};
pub(super) type FsSortingInit = unsafe extern "C" fn() -> c_int;
pub(super) type FsSortingShutdown = unsafe extern "C" fn();
pub(super) type FsSortingVersion = unsafe extern "C" fn(*mut c_char, c_int) -> c_int;
pub(super) type FsSortingLastError = unsafe extern "C" fn(*mut c_char, c_int) -> c_int;
pub(super) type FsCameraAvailable = unsafe extern "C" fn() -> c_int;
pub(super) type FsSortingLoadModel =
    unsafe extern "C" fn(*const c_char, *mut c_char, c_int) -> c_int;
pub(super) type FsSortingLoadCalibration =
    unsafe extern "C" fn(*const c_char, *const c_char, *mut c_char, c_int) -> c_int;
pub(super) type FsSortingSetCameraWavelengths =
    unsafe extern "C" fn(*const f32, c_int, *mut c_char, c_int) -> c_int;
pub(super) type FsSortingSetDisplay =
    unsafe extern "C" fn(c_int, c_int, c_int, f32, f32, f32, *mut c_char, c_int) -> c_int;
pub(super) type FsSortingClassifyFrameBgr = unsafe extern "C" fn(
    *const f32, // band_major (входной кадр)
    c_int,      // samples (ширина линии в пикселях)
    c_int,      // bands (количество спектральных полос)
    *mut u8,    // out_labels (выходные метки)
    c_int,      // out_cap
    *mut u8,    // out_bgr (выходная картинка B, G, R)
    c_int,      // bgr_cap
) -> c_int;
pub(super) type FsCameraSearch = unsafe extern "C" fn(*const c_char, *mut c_char, c_int) -> c_int;
pub(super) type FsCameraSerialNumber = unsafe extern "C" fn(c_int, *mut c_char, c_int) -> c_int;

pub(super) type FsSortingSetSampleRange =
    unsafe extern "C" fn(c_int, c_int, *mut c_char, c_int) -> c_int;
pub(super) type FsCameraSetFrameRate = unsafe extern "C" fn(f32) -> c_int;
pub(super) type FsCameraSetExposureTime = unsafe extern "C" fn(f32) -> c_int;
pub(super) type FsCameraSetGain = unsafe extern "C" fn(f32) -> c_int;
