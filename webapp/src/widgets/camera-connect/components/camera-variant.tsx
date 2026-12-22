import { Camera } from "lucide-react";
import type { ComponentProps } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface CameraVariantProps extends ComponentProps<"button"> {
  cameraName: string;
  isSelected: boolean;
  isConnected: boolean;
}

export const CameraVatiant = ({
  cameraName,
  isSelected,
  isConnected,
  ...props
}: CameraVariantProps) => {
  return (
    <Button
      variant="outline"
      className="w-[43.333dvh] py-2 px-3  flex justify-between"
      {...props}
    >
      <div className="flex justify-start items-center gap-2">
        {" "}
        <Camera className={cn("w-4 h-4", isSelected && "text-emerald-400")} />
        <p className="text-sm font-medium">{cameraName}</p>
      </div>
      {isConnected && (
        <Badge
          variant="outline"
          className="border-emerald-400/50 text-emerald-400"
        >
          Connected
        </Badge>
      )}
    </Button>
  );
};
