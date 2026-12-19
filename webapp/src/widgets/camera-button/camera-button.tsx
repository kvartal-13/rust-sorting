import { Camera } from "lucide-react";

import { Button } from "@/components/ui/button";

export const CameraButton = () => {
  return (
    <Button variant="outline" className="h-[75%] gap-2">
      <Camera className="size-4" />
      <span className="size-2 rounded-full bg-zinc-400" />
      <span>Camera</span>
    </Button>
  );
};
