import { TransportProvider } from "@connectrpc/connect-query";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

import { Layout } from "./app/layout/layout";
import { transport } from "./lib/grps";
import { CameraConnect } from "./widgets/camera-connect/camera-connect";
import { WaterFall } from "./widgets/canvas-waterfall/waterfall";

function App() {
  const queryClient = new QueryClient();
  return (
    <TransportProvider transport={transport}>
      <QueryClientProvider client={queryClient}>
        <Layout>
          <WaterFall />
          <CameraConnect />
        </Layout>
      </QueryClientProvider>
    </TransportProvider>
  );
}

export default App;
