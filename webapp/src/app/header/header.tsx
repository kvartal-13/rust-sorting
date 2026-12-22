import { Separator } from "@base-ui/react";
import { Settings } from "lucide-react";
import type { ComponentProps } from "react";

import { Button } from "@/components/ui/button";
import { useAppStore } from "@/lib/stores";
import { cn } from "@/lib/utils";
import { Brand, CameraButton } from "@/widgets";
export const Header = ({ className, ...props }: ComponentProps<"div">) => {
  const { openModal, system } = useAppStore((state) => state);
  return (
    <div
      className={cn(
        "flex flex-row items-center bg-card gap-3 px-5   border-b border-border",
        className,
      )}
      {...props}
    >
      <Brand />
      <Separator
        orientation="vertical"
        className="h-1/2 w-px bg-border shrink-0"
      />
      <CameraButton />
      <Button
        variant={"outline"}
        disabled={system.status === "disconnected"}
        className="h-[75%] gap-2"
        onClick={() => {
          openModal("camera-settings");
        }}
      >
        <Settings className="size-4" />
        <span>Camera settings</span>
      </Button>
    </div>
  );
};
