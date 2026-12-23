use crate::{camera_settings::CameraSettings, sdk::FigSpecSdk};

pub(super) fn apply_to_sdk(
    sdk: &FigSpecSdk,
    from: &CameraSettings,
    to: &CameraSettings,
    apply_hw: bool,
) -> Result<(), String> {
    sdk.set_sample_range(to.roi_start, to.roi_end)?;
    if apply_hw {
        if to.exposure_us < from.exposure_us {
            sdk.camera_set_exposure_time(to.exposure_us)?;
            sdk.camera_set_frame_rate(to.fps)?;
        } else {
            sdk.camera_set_frame_rate(to.fps)?;
            sdk.camera_set_exposure_time(to.exposure_us)?;
        }
        sdk.camera_set_gain(to.gain as f32)?;
    }
    Ok(())
}

pub(super) fn rollback_sdk(
    sdk: &FigSpecSdk,
    failed: &CameraSettings,
    old: &CameraSettings,
    apply_hw: bool,
) {
    let log = |name: &str, r: Result<(), String>| {
        if let Err(e) = r {
            tracing::warn!("rollback {name} failed: {e}");
        }
    };

    log("roi", sdk.set_sample_range(old.roi_start, old.roi_end));
    if apply_hw {
        if old.exposure_us < failed.exposure_us {
            log("exposure", sdk.camera_set_exposure_time(old.exposure_us));
            log("fps", sdk.camera_set_frame_rate(old.fps));
        } else {
            log("fps", sdk.camera_set_frame_rate(old.fps));
            log("exposure", sdk.camera_set_exposure_time(old.exposure_us));
        }
        log("gain", sdk.camera_set_gain(old.gain as f32));
    }
}
