import type React from "react";

interface PushStripProps {
  rgba: Uint8ClampedArray<ArrayBuffer>;
  rows: number;
  canvas: HTMLCanvasElement;
  wigth: number;
  height: number;
}

export const pushStrip = ({
  rgba,
  rows,
  canvas,
  wigth,
  height,
}: PushStripProps) => {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  // 1. Сдвигаем существующее изображение вниз на `rows` пикселей
  ctx.drawImage(
    canvas,
    0,
    0,
    wigth,
    height - rows,
    0,
    rows,
    wigth,
    height - rows,
  );

  // 2. Вставляем новую полосу в самый верх (y = 0)
  const imgData = new ImageData(rgba, wigth, rows);
  ctx.putImageData(imgData, 0, 0);
};
