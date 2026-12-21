import { Footer } from "../footer/footer";
import { Header } from "../header/header";

export const Layout = ({ children }: { children: React.ReactNode }) => {
  return (
    <div className="h-dvh w-dvw flex flex-col overflow-hidden bg-background text-foreground">
      <Header className="w-full h-[5.28dvh] shrink-0" />
      <div className="w-full flex-1 min-h-0 flex">{children}</div>
      <Footer className="w-full h-[2.96dvh] shrink-0" />
    </div>
  );
};
