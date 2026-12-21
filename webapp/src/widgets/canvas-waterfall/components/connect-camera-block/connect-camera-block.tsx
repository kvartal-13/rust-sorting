import { ChevronRight, Plug } from "lucide-react";

import Camera from "@/assets/camera.svg?react";
import { Button } from "@/components/ui/button";
import { useAppStore } from "@/lib/stores";
export const ConnectCameraBlock = () => {
  const {openModal,system } = useAppStore((state) => state);
  if (system.status !== 'disconnected') return null
  return (
    <div className="w-[32.593dvh] h-[26.296dvh] flex flex-col items-center justify-between text-center absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2">
      <Camera className="w-[12.7778dvh] h-[10.37dvh]" />
      <p className="text-lg font-bold">Camera is not connected</p>
      <p className="text-muted-foreground text-xs leading-relaxed">
        Connect the camera, then select preview or start sorting.
      </p>
      <Button
        variant="outline"
        onClick={() => {
          openModal('connect-camera');
        }}
        className="text-emerald-400"
      >
        <Plug />
        <p className="text-sm font-medium">Connect Camera</p>
        <ChevronRight />
      </Button>
    </div>
  );
};
