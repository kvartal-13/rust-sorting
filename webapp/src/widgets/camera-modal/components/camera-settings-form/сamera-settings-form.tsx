import { Separator } from "@base-ui/react";
import { useMutation } from "@connectrpc/connect-query";
import { useState, type SubmitEvent } from "react";

import { NumericField } from "./components";
import type { Draft } from "./types";
import { toDraft, validate } from "./utils";

import { Button } from "@/components/ui/button";
import { DialogFooter } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { SortingService } from "@/gen/sorting/v1/sorting_pb";
import { useAppState } from "@/hooks/use-app-state";

export const CameraSettingsForm = () => {
  const initialValues = useAppState().cameraSettings;
  const [draft, setDraft] = useState<Draft>(() => toDraft(initialValues));
  const { errors, parsed, isValid } = validate(draft, 640);
  const isDirty =
    parsed !== null &&
    (parsed.fps !== initialValues.fps ||
      parsed.exposureUs !== initialValues.exposureUs ||
      parsed.gain !== initialValues.gain ||
      parsed.roiStart !== initialValues.roiStart ||
      parsed.roiEnd !== initialValues.roiEnd);
  const setField = <K extends keyof Draft>(key: K, value: Draft[K]) => {
    setDraft((prev) => ({ ...prev, [key]: value }));
  };
  const saveSettingsMutation = useMutation(
    SortingService.method.setCameraSettings,
  );
  const handleSubmit = (e: SubmitEvent<HTMLFormElement>) => {
    e.preventDefault();
    if (parsed == null || !isDirty || saveSettingsMutation.isPending) return;
    saveSettingsMutation.mutate({ settings: parsed });
  };
  return (
    <form onSubmit={handleSubmit} className="space-y-5">
      <section className="space-y-3">
        <h4 className="text-sm font-medium">Acquisition</h4>
        <div className="grid grid-cols-3 gap-3">
          <NumericField
            id="cam-fps"
            label="FPS, lines/s"
            value={draft.fps}
            error={errors.fps}
            onChange={(v) => {
              setField("fps", v);
            }}
          />
          <NumericField
            id="cam-exposure"
            label="Exposure, µs"
            value={draft.exposureUs}
            error={errors.exposureUs}
            onChange={(v) => {
              setField("exposureUs", v);
            }}
          />
          <div className="space-y-1.5">
            <Label htmlFor="cam-gain" className="text-xs text-muted-foreground">
              Gain
            </Label>
            <Select
              value={draft.gain}
              onValueChange={(v) => {
                if (v === "0" || v === "1" || v === "2") setField("gain", v);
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

      <section className="space-y-3">
        <div className="flex items-center justify-between">
          <h4 className="text-sm font-medium">Pixel ROI</h4>
        </div>
        <div className="grid grid-cols-2 gap-3">
          <NumericField
            id="cam-roi-start"
            label="From"
            value={draft.roiStart}
            error={errors.roiStart}
            onChange={(v) => {
              setField("roiStart", v);
            }}
          />
          <NumericField
            id="cam-roi-end"
            label="To"
            value={draft.roiEnd}
            error={errors.roiEnd}
            onChange={(v) => {
              setField("roiEnd", v);
            }}
          />
        </div>
      </section>

      <DialogFooter>
        <Button
          type="submit"
          disabled={!isValid || !isDirty || saveSettingsMutation.isPending}
        >
          {saveSettingsMutation.isPending ? "Applying..." : "Apply"}
        </Button>
      </DialogFooter>
    </form>
  );
};
