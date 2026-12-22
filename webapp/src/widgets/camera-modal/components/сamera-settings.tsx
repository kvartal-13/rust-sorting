import { Separator } from "@base-ui/react";
import { useState, type SubmitEvent } from "react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";

interface CameraSettingsProps {
  closeModal: () => void;
  activeModal: "camera-settings" | "connect-camera" | null;
  initialValues?: CameraSettings;
  onApply: (settings: CameraSettings) => void;
  onCancel?: () => void;
}
export type GainLevel = 0 | 1 | 2;

export interface CameraSettings {
  fps: number;
  exposureUs: number;
  gain: GainLevel;
  roiStart: number;
  roiEnd: number;
}
const DEFAULT_SETTINGS: CameraSettings = {
  fps: 240,
  exposureUs: 3500,
  gain: 1,
  roiStart: 0,
  roiEnd: 639,
};
interface Draft {
  fps: string;
  exposureUs: string;
  gain: `${GainLevel}`;
  roiStart: string;
  roiEnd: string;
}
type Errors = Partial<Record<keyof Draft, string>>;

function toDraft(v: CameraSettings): Draft {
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

function validate(draft: Draft, sensorWidth: number) {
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
          gain: Number(draft.gain) as GainLevel,
          roiStart,
          roiEnd,
        }
      : null;

  return { errors, parsed, isValid };
}
export const CameraSettings = ({
  closeModal,
  initialValues = DEFAULT_SETTINGS,
  activeModal,
  onApply,
  onCancel,
}: CameraSettingsProps) => {
  const [draft, setDraft] = useState<Draft>(() => toDraft(initialValues));
  const { errors, parsed, isValid } = validate(draft, 640);

  const setField = <K extends keyof Draft>(key: K, value: Draft[K]) => {
    setDraft((prev) => ({ ...prev, [key]: value }));
  };

  const handleSubmit = (e: SubmitEvent<HTMLFormElement>) => {
    e.preventDefault();
    if (!parsed) return;
    onApply(parsed);
  };
  return (
    <Dialog open={activeModal === "camera-settings"} onOpenChange={closeModal}>
      <DialogContent>
        <form onSubmit={handleSubmit} className="space-y-5">
          <DialogHeader>
            <DialogTitle>Camera settings</DialogTitle>
            <DialogDescription>
              Adjust frame rate, exposure, gain, and pixel ROI
            </DialogDescription>
          </DialogHeader>
          <section className="space-y-3">
            <h4 className="text-sm font-medium">Acquisition</h4>
            <div className="grid grid-cols-3 gap-3">
              <div className="space-y-1.5">
                <Label
                  htmlFor="cam-fps"
                  className="text-xs text-muted-foreground"
                >
                  FPS, lines/s
                </Label>
                <Input
                  id="cam-fps"
                  inputMode="numeric"
                  className="font-mono"
                  value={draft.fps}
                  onChange={(e) => {
                    setField("fps", e.target.value);
                  }}
                />
                {(errors.fps ?? "") && (
                  <p className="text-xs text-destructive">{errors.fps}</p>
                )}
              </div>

              <div className="space-y-1.5">
                <Label
                  htmlFor="cam-exposure"
                  className="text-xs text-muted-foreground"
                >
                  Exposure, µs
                </Label>
                <Input
                  id="cam-exposure"
                  inputMode="numeric"
                  className="font-mono"
                  value={draft.exposureUs}
                  onChange={(e) => {
                    setField("exposureUs", e.target.value);
                  }}
                />
                {(errors.exposureUs ?? "") && (
                  <p className="text-xs text-destructive">
                    {errors.exposureUs}
                  </p>
                )}
              </div>

              <div className="space-y-1.5">
                <Label
                  htmlFor="cam-gain"
                  className="text-xs text-muted-foreground"
                >
                  Gain
                </Label>
                <Select
                  value={draft.gain}
                  onValueChange={(v) => {
                    if (v === "0" || v === "1" || v === "2") {
                      setField("gain", v);
                    }
                  }}
                >
                  <SelectTrigger id="cam-gain" className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="0">High (0)</SelectItem>
                    <SelectItem value="1">Medium (1)</SelectItem>
                    <SelectItem value="2">Low (2)</SelectItem>
                  </SelectContent>
                </Select>
              </div>
            </div>
          </section>

          <Separator />

          {/* Pixel ROI */}
          <section className="space-y-3">
            <div className="flex items-center justify-between">
              <h4 className="text-sm font-medium">Pixel ROI</h4>
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div className="space-y-1.5">
                <Label
                  htmlFor="cam-roi-start"
                  className="text-xs text-muted-foreground"
                >
                  From
                </Label>
                <Input
                  id="cam-roi-start"
                  inputMode="numeric"
                  className="font-mono"

                  value={draft.roiStart}
                  onChange={(e) => {
                    setField("roiStart", e.target.value);
                  }}
                />
                {(errors.roiStart ?? "") && (
                  <p className="text-xs text-destructive">{errors.roiStart}</p>
                )}
              </div>

              <div className="space-y-1.5">
                <Label
                  htmlFor="cam-roi-end"
                  className="text-xs text-muted-foreground"
                >
                  To
                </Label>
                <Input
                  id="cam-roi-end"
                  inputMode="numeric"
                  className="font-mono"

                  value={draft.roiEnd}
                  onChange={(e) => {
                    setField("roiEnd", e.target.value);
                  }}
                />
                {(errors.roiEnd ?? "") && (
                  <p className="text-xs text-destructive">{errors.roiEnd}</p>
                )}
              </div>
            </div>
          </section>

          <DialogFooter>
            {onCancel && (
              <Button type="button" variant="ghost" onClick={onCancel}>
                Cancel
              </Button>
            )}
            <Button type="submit" disabled={!isValid}>
              Apply
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
};
