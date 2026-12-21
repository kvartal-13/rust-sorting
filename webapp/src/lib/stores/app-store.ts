import { create } from "zustand";

interface AppStore {
  isStreaming: boolean;
  setStreaming: (v: boolean) => void;
}

export const AppStore = create<AppStore>()((set) => ({
  isStreaming: false,
  setStreaming: (v: boolean) => {
    set({ isStreaming: v });
  },
}));
