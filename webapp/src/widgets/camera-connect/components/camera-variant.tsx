import { Camera } from "lucide-react";
import type { ComponentProps } from "react";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface CameraVariantProps extends ComponentProps<"button"> {
  cameraName: string;
  isSelected: boolean;
}

export const CameraVatiant = ({
  cameraName,
  isSelected,
  ...props
}: CameraVariantProps) => {
  return (
    <Button
      variant="outline"
      className="w-[43.333dvh] flex justify-start items-center py-2 px-3 gap-2 b"
      {...props}
    >
      <Camera className={cn("w-4 h-4", isSelected && "text-emerald-400")} />
      <p className="text-sm font-medium">{cameraName}</p>
    </Button>
  );
};
