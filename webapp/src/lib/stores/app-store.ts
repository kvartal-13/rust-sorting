import { create } from "zustand";

interface AppStore {
  isStreaming: boolean;
  setStreaming: (v: boolean) => void;
  connectCamera: boolean;
  setConnectCamera: (v: boolean) => void;
}

export const AppStore = create<AppStore>()((set) => ({
  isStreaming: false,
  setStreaming: (v: boolean) => {
    set({ isStreaming: v });
  },
  connectCamera: false,
  setConnectCamera(v) {
    set({ connectCamera: v });
  },
}));
