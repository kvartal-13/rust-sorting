import { TransportProvider } from "@connectrpc/connect-query";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

import { Layout } from "./app/layout/layout";
import { AppStateGuard } from "./app/state-guard/state-guard";
import { transport } from "./lib/grps";
import { CameraModal } from "./widgets/camera-modal/camera-modal";
import { WaterFall } from "./widgets/canvas-waterfall/waterfall";

function App() {
  const queryClient = new QueryClient();
  return (
    <TransportProvider transport={transport}>
      <QueryClientProvider client={queryClient}>
        <AppStateGuard>
          <Layout>
            <WaterFall />
            <CameraModal />
          </Layout>
        </AppStateGuard>
      </QueryClientProvider>
    </TransportProvider>
  );
}

export default App;
