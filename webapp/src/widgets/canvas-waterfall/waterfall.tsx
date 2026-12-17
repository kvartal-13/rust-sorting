import { useRef, useState } from "react";

import { grpc } from "../../lib/grps";

import { pushStrip } from "./utils";
const WIDTH = 640; // samples из .hdr
const HEIGHT = 600; // высота видимой ленты
const BATCH_ROWS = 25;
export const WaterFall = () => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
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

  return (
    <div style={{ padding: 20, fontFamily: "sans-serif" }}>
      <div
        style={{
          marginBottom: 12,
          display: "flex",
          gap: 12,
          alignItems: "center",
        }}
      >
        <span>
          WS: <b>{status}</b>
        </span>
        <button
          onClick={() => {
            if (canvasRef.current == null) return;
            void start(canvasRef.current);
          }}
        >
          Кинуть тестовую полосу
        </button>
      </div>

      <canvas
        ref={canvasRef}
        width={WIDTH}
        height={HEIGHT}
        style={{
          border: "1px solid #444",
          background: "#000",
          display: "block",
        }}
      />
    </div>
  );
};
