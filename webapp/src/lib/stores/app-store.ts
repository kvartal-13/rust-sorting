import { create } from "zustand";

export type SystemState =
  | { status: "disconnected" }
  | { status: "idle"; cameraName: string }
  | { status: "previewing"; cameraName: string; paused: boolean }
  | { status: "sorting"; cameraName: string; paused: boolean };

export type ActiveModal = "connect-camera" | "camera-settings" | null;

interface AppStore {
  system: SystemState;
  activeModal: ActiveModal;

  setConnected: (cameraName: string) => void;
  setDisconnected: () => void;
  startPreview: () => void;
  startSorting: () => void;
  togglePause: () => void;
  stopStream: () => void;

  openModal: (modal: Exclude<ActiveModal, null>) => void;
  closeModal: () => void;
}

export const useAppStore = create<AppStore>((set) => ({
  system: { status: "disconnected" },
  activeModal: null,

  setConnected: (cameraName) => { set({ system: { status: "idle", cameraName } }); },

  setDisconnected: () => { set({ system: { status: "disconnected" } }); },

  startPreview: () => { set((s) =>
      s.system.status === "idle"
        ? { system: { status: "previewing", cameraName: s.system.cameraName, paused: false } }
        : s
    ); },

  startSorting: () => { set((s) =>
      s.system.status === "idle"
        ? { system: { status: "sorting", cameraName: s.system.cameraName, paused: false } }
        : s
    ); },

  togglePause: () => { set((s) =>
      s.system.status === "previewing" || s.system.status === "sorting"
        ? { system: { ...s.system, paused: !s.system.paused } }
        : s
    ); },

  stopStream: () => { set((s) =>
      s.system.status === "previewing" || s.system.status === "sorting"
        ? { system: { status: "idle", cameraName: s.system.cameraName } }
        : s
    ); },

  openModal: (modal) => { set({ activeModal: modal }); },
  closeModal: () => { set({ activeModal: null }); },
}));
