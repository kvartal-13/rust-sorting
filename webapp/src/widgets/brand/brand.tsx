import Logo from "@/assets/logo.svg?react";
export const Brand = () => {
  return (
    <div className="flex flex-row items-center gap-2.5 h-full">
      <Logo className="h-[2.96dvh] w-[2.96dvh]" />
      <div className="flex flex-col items-start justify-center ">
        <p className="text-sm font-bold">EcoVision</p>
        <p className="text-[12px] text-muted-foreground">Plastic sorting</p>
      </div>
    </div>
  );
};
