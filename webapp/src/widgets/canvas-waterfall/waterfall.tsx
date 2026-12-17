import { useRef, useState } from "react";

import { pushStrip } from "./utils";
const WIDTH = 640; // samples из .hdr
const HEIGHT = 600; // высота видимой ленты
const BATCH_ROWS = 25;
export const WaterFall = () => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [status, setStatus] = useState("disconnected");
  const pushTestStrip = (canvas: HTMLCanvasElement) => {
    const buf = new Uint8ClampedArray(WIDTH * BATCH_ROWS * 4);
    const r = Math.floor(Math.random() * 255);
    const g = Math.floor(Math.random() * 255);
    const b = Math.floor(Math.random() * 255);

    for (let i = 0; i < buf.length; i += 4) {
      buf[i] = r;
      buf[i + 1] = g;
      buf[i + 2] = b;
      buf[i + 3] = 255; // Alpha = непрозрачный
    }
    pushStrip({
      rgba: buf,
      rows: BATCH_ROWS,
      wigth: WIDTH,
      height: HEIGHT,
      canvas,
    });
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
            pushTestStrip(canvasRef.current);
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
