import { useMutation } from "@connectrpc/connect-query";
import { useState, type SubmitEvent } from "react";

import type { Draft } from "./types";
import { toDraft, validate } from "./utils";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { SortingService } from "@/gen/sorting/v1/sorting_pb";
import { useAppState } from "@/hooks/use-app-state";

interface NumericFieldProps {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  error?: string;
}

export const NumericField = ({
  id,
  label,
  value,
  onChange,
  error,
}: NumericFieldProps) => (
  <div className="space-y-1.5">
    <Label htmlFor={id} className="text-xs text-muted-foreground">
      {label}
    </Label>
    <Input
      id={id}
      inputMode="numeric"
      className="font-mono"
      value={value}
      onChange={(e) => {
        onChange(e.target.value);
      }}
    />
    {error != null && <p className="text-xs text-destructive">{error}</p>}
  </div>
);
