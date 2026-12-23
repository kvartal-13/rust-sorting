import type { CameraSettings, Draft, Errors, GainLevel } from "./types";

export function toDraft(v: CameraSettings): Draft {
  return {
    fps: String(v.fps),
    exposureUs: String(v.exposureUs),
    gain: String(v.gain) as `${GainLevel}`,
    roiStart: String(v.roiStart),
    roiEnd: String(v.roiEnd),
  };
}

function parseIntStrict(raw: string): number | null {
  const trimmed = raw.trim();
  if (!trimmed) return null;
  const n = Number(trimmed);
  return Number.isInteger(n) ? n : null;
}

export function validate(draft: Draft, sensorWidth: number) {
  const errors: Errors = {};
  const maxIndex = sensorWidth - 1;

  const fps = parseIntStrict(draft.fps);
  if (fps === null || fps <= 0) errors.fps = "Must be > 0";

  const exposureUs = parseIntStrict(draft.exposureUs);
  if (exposureUs === null || exposureUs <= 0) errors.exposureUs = "Must be > 0";

  const roiStart = parseIntStrict(draft.roiStart);
  if (roiStart === null || roiStart < 0 || roiStart > maxIndex) {
    errors.roiStart = `0–${maxIndex}`;
  }

  const roiEnd = parseIntStrict(draft.roiEnd);
  if (roiEnd === null || roiEnd < 0 || roiEnd > maxIndex) {
    errors.roiEnd = `0–${maxIndex}`;
  } else if (roiStart !== null && roiEnd <= roiStart) {
    errors.roiEnd = "Must be > From";
  }

  const isValid = Object.keys(errors).length === 0;
  const hasErrors = Object.keys(errors).length > 0;
  const parsed: CameraSettings | null =
    !hasErrors &&
    fps !== null &&
    exposureUs !== null &&
    roiStart !== null &&
    roiEnd !== null
      ? {
          fps,
          exposureUs,
          gain: Number(draft.gain),
          roiStart,
          roiEnd,
        }
      : null;

  return { errors, parsed, isValid };
}
