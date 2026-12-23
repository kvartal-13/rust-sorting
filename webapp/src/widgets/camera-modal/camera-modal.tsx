import { useMutation, useQuery } from "@connectrpc/connect-query";
import { Plug, RefreshCw } from "lucide-react";
import { useState } from "react";

import { CameraSettingsForm, CameraVatiant } from "./components";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { SortingService } from "@/gen/sorting/v1/sorting_pb";
import { useAppStore } from "@/lib/stores";
import { cn } from "@/lib/utils";

export const CameraModal = () => {
  const { setConnected, activeModal, closeModal, system, setDisconnected } =
    useAppStore((state) => state);
  const [selectedCamName, setSelectedCamName] = useState("");
  const { data, refetch } = useQuery(SortingService.method.listCameras);
  const openCamera = useMutation(SortingService.method.openCamera);
  const closeCamera = useMutation(SortingService.method.closeCamera);
  const handleConnect = () => {
    if (selectedCamName === "") return;
    openCamera.mutate({ cameraName: selectedCamName });
    setConnected(selectedCamName);
    closeModal();
  };
  const handleDisconnect = () => {
    if (selectedCamName === "") return;
    closeCamera.mutate({});
    setDisconnected();
    closeModal();
  };
  if (!data) return null;
  return (
    <>
      <Dialog open={activeModal === "connect-camera"} onOpenChange={closeModal}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Connect Camera</DialogTitle>
            <DialogDescription>Select a video stream source</DialogDescription>
          </DialogHeader>
          {data.cameras.map((camera) => (
            <CameraVatiant
              key={camera}
              isSelected={selectedCamName === camera}
              isConnected={
                system.status !== "disconnected" && system.cameraName === camera
              }
              cameraName={camera}
              onClick={() => {
                setSelectedCamName(camera);
              }}
            />
          ))}
          <div className="flex justify-between">
            <Button variant="outline" onClick={() => void refetch()}>
              <RefreshCw />
              Refresh list
            </Button>
            {system.status === "disconnected" ? (
              <Button
                variant="default"
                className={cn(
                  selectedCamName !== "" &&
                    "bg-emerald-400 text-zinc-950 hover:bg-emerald-300",
                )}
                onClick={handleConnect}
              >
                <Plug />
                Connect
              </Button>
            ) : (
              <Button
                variant="default"
                disabled={selectedCamName !== system.cameraName}
                className={cn(
                  selectedCamName === system.cameraName &&
                    "bg-red-400/30 text-red-400 hover:bg-emerald-300",
                )}
                onClick={handleDisconnect}
              >
                <Plug />
                Disconnect
              </Button>
            )}
          </div>
        </DialogContent>
      </Dialog>
      <Dialog
        open={activeModal === "camera-settings"}
        onOpenChange={closeModal}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Camera settings</DialogTitle>
            <DialogDescription>
              Adjust frame rate, exposure, gain, and pixel ROI
            </DialogDescription>
          </DialogHeader>
          <CameraSettingsForm />
        </DialogContent>
      </Dialog>
    </>
  );
};
