import { Camera } from "lucide-react";

import { Button } from "@/components/ui/button";
import { AppStore } from "@/lib/stores";

export const CameraButton = () => {
  const { setStreaming } = AppStore((state) => state);

  const onClick = () => {
    setStreaming(true);
  };
  return (
    <Button variant="outline" className="h-[75%] gap-2" onClick={onClick}>
      <Camera className="size-4" />
      <span className="size-2 rounded-full bg-zinc-400" />
      <span>Camera</span>
    </Button>
  );
};
