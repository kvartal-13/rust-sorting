import { useEffect, useRef, useState } from "react";

import { grpc } from "../../lib/grps";

import { ConnectCameraBlock, ViewportCorners } from "./components";
import { pushStrip } from "./utils";

import { AppStore } from "@/lib/stores";
const WIDTH = 640; // samples из .hdr
const HEIGHT = 600; // высота видимой ленты
const BATCH_ROWS = 25;
export const WaterFall = () => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const { isStreaming } = AppStore((state) => state);
  const [status, setStatus] = useState("disconnected");
  const start = async (canvas: HTMLCanvasElement) => {
    for await (const frame of grpc.streamFrames({
      batchRows: 25,
      targetFps: 20,
    })) {
      pushStrip({
        rgba: frame.rgba,
        rows: frame.rows,
        width: WIDTH,
        height: HEIGHT,
        canvas,
      });
    }
  };
  useEffect(() => {
    if (isStreaming && canvasRef.current) {
      void start(canvasRef.current);
    }
  }, [isStreaming]);

  return (
    // <div style={{ padding: 20, fontFamily: "sans-serif" }}>
    //   <div
    //     style={{
    //       marginBottom: 12,
    //       display: "flex",
    //       gap: 12,
    //       alignItems: "center",
    //     }}
    //   >
    //     <span>
    //       WS: <b>{status}</b>
    //     </span>
    //     <button
    //       onClick={() => {
    //         if (canvasRef.current == null) return;
    //         void start(canvasRef.current);
    //       }}
    //     >
    //       Кинуть тестовую полосу
    //     </button>
    //   </div>
    <div className="bg-viewport-grid relative h-full w-full overflow-hidden border border-zinc-800">
      <ViewportCorners />
      <ConnectCameraBlock />
      <canvas
        ref={canvasRef}
        width={WIDTH}
        height={HEIGHT}
        className="block h-full w-full"
      />
    </div>
  );
  {
    /* </div> */
  }
};
