interface PushStripProps {
  rgba: Uint8Array;
  rows: number;
  canvas: HTMLCanvasElement;
  width: number;
  height: number;
}

export const pushStrip = ({
  rgba,
  rows,
  canvas,
  width,
  height,
}: PushStripProps) => {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  // 1. Сдвигаем существующее изображение вниз на `rows` пикселей
  ctx.drawImage(
    canvas,
    0,
    rows,
    width,
    height - rows,
    0,
    0,
    width,
    height - rows,
  );

  // 2. Вставляем новую полосу в самый верх (y = 0)
  const clamped = new Uint8ClampedArray(
    rgba.buffer as ArrayBuffer,
    rgba.byteOffset,
    rgba.byteLength,
  );
  const img = new ImageData(clamped, width, rows);
  ctx.putImageData(img, 0, height - rows);
};
