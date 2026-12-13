import { imagePoint, type View } from '@weedout/viewport';

export type EditState = {
  width: number; height: number; undo: boolean; redo: boolean; reset: boolean;
  settings: number[]; edge: string;
};
export type Tool = 'compare' | 'erase' | 'restore';
type Point = [number, number];

// Preview dimensions are rounded independently. Keep both axes in source pixels.
export function sourceView(view: View, { width, height }: EditState) {
  return {
    ...view, photo: { width, height },
    scale: view.scale * view.photo.width / width,
    scaleY: view.scale * view.photo.height / height,
  };
}

export function startStroke(view: ReturnType<typeof sourceView>, source: HTMLImageElement,
  result: HTMLImageElement, radius: number, restore: boolean) {
  const layer = document.createElement('canvas');
  layer.width = result.naturalWidth;
  layer.height = result.naturalHeight;
  const { width, height } = layer;
  const ctx = layer.getContext('2d', { willReadFrequently: true })!;
  function pixels(image: HTMLImageElement) {
    ctx.globalCompositeOperation = 'copy';
    ctx.drawImage(image, 0, 0, width, height);
    return ctx.getImageData(0, 0, width, height);
  }
  const target = restore ? pixels(source).data : undefined;
  const output = pixels(result);
  const base = output.data.slice();
  const coverage = new Uint8Array(width * height);
  const sx = width / view.photo.width;
  const sy = height / view.photo.height;
  const points: Point[] = [];

  function add(position: { x: number; y: number }) {
    const { x } = imagePoint(view, position);
    const y = (position.y - view.y) / view.scaleY;
    const [a, b] = points.at(-1) ?? [x, y];
    const dx = x - a, dy = y - b;
    const length2 = dx * dx + dy * dy;
    if (points.length && !length2) return;

    // Visit only the new segment, with a one-preview-pixel antialiasing fringe.
    const left = Math.max(0, Math.floor((Math.min(x, a) - radius) * sx) - 1);
    const top = Math.max(0, Math.floor((Math.min(y, b) - radius) * sy) - 1);
    const right = Math.min(width, Math.ceil((Math.max(x, a) + radius) * sx) + 1);
    const bottom = Math.min(height, Math.ceil((Math.max(y, b) + radius) * sy) + 1);
    for (let row = top; row < bottom; row++) {
      const v = (row + .5) / sy - b;
      for (let col = left; col < right; col++) {
        const i = row * width + col;
        if (coverage[i] === 255) continue;
        const u = (col + .5) / sx - a;
        const t = length2 ? Math.max(0, Math.min(1, (u * dx + v * dy) / length2)) : 0;
        const distance = Math.sqrt((u - t * dx) ** 2 + (v - t * dy) ** 2);
        const weight = Math.round(255 * Math.min(1, .5 + (radius - distance) * Math.min(sx, sy)));
        if (weight <= coverage[i]) continue;
        coverage[i] = weight;

        // Interpolate premultiplied colors once from the pre-stroke pixels.
        const p = i * 4;
        const from = base[p + 3] * (255 - weight);
        const to = (target?.[p + 3] ?? 0) * weight;
        output.data[p + 3] = (from + to) / 255;
        if (target && to) {
          for (let c = p; c < p + 3; c++) {
            output.data[c] = (base[c] * from + target[c] * to) / (from + to);
          }
        }
      }
    }
    if (right > left && bottom > top) ctx.putImageData(output, 0, 0, left, top, right - left, bottom - top);
    points.push([x, y]);
  }
  return { layer, points, add };
}
