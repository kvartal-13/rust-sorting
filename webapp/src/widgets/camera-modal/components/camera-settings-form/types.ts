import type { Message } from "@bufbuild/protobuf";

import type { CameraSettings as PbCameraSettings } from "@/gen/sorting/v1/sorting_pb";

export type GainLevel = 0 | 1 | 2;

export type CameraSettings = Omit<PbCameraSettings, keyof Message>;

export interface Draft {
  fps: string;
  exposureUs: string;
  gain: `${GainLevel}`;
  roiStart: string;
  roiEnd: string;
}
export type Errors = Partial<Record<keyof Draft, string>>;
