import { Camera } from "lucide-react";

import { Button } from "@/components/ui/button";
import { useAppStore } from "@/lib/stores";
import { cn } from "@/lib/utils";

export const CameraButton = () => {
  const { system, openModal } = useAppStore((state) => state);

  const onClick = () => {
    openModal("connect-camera");
  };
  return (
    <Button variant="outline" className="h-[75%] gap-2" onClick={onClick}>
      <Camera className="size-4" />
      <span
        className={cn(
          "size-2 rounded-full bg-zinc-400",
          system.status !== "disconnected" && "bg-emerald-400",
        )}
      />
      <span>
        {system.status === "disconnected"
          ? "Connect Camera"
          : system.cameraName}
      </span>
    </Button>
  );
};
