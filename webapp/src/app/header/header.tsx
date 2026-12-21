import { Separator } from "@base-ui/react";
import type { ComponentProps } from "react";

import { cn } from "@/lib/utils";
import { Brand, CameraButton } from "@/widgets";
export const Header = ({ className, ...props }: ComponentProps<"div">) => {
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
    </div>
  );
};
