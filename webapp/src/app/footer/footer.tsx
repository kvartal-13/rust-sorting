import type { ComponentProps } from "react";

import { cn } from "@/lib/utils";
export const Footer = ({ className, ...props }: ComponentProps<"div">) => {
  return (
    <div className={cn("flex flex-row bg-card", className)} {...props}></div>
  );
};
