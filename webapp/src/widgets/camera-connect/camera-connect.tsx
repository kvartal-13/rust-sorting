import { AppStore } from "@/lib/stores";

export const CameraConnect = () => {
  const { connectCamera, setConnectCamera } = AppStore((state) => state);
};
