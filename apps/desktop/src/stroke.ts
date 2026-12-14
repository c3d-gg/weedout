import { imagePoint, type View } from '@weedout/viewport';

export type EditState = {
  width: number; height: number; undo: boolean; redo: boolean; reset: boolean;
  run: string | null; corrected: boolean; model: string | null; device: string | null;
  settings: number[]; edge: string; segmenter: string | null;
};
export type Cutout = Pick<EditState, 'width' | 'height' | 'run' | 'model' | 'device' | 'corrected' | 'segmenter' | 'edge'> & { url: string };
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

export function brushPoint(view: ReturnType<typeof sourceView>, position: { x: number; y: number }, diameter: number): Point {
  function coordinate(value: number) {
    const point = Math.fround(value);
    return diameter === 1 ? Math.floor(point) + .5 : point;
  }
  return [coordinate(imagePoint(view, position).x), coordinate((position.y - view.y) / view.scaleY)];
}

export function startStroke(view: ReturnType<typeof sourceView>, source: HTMLImageElement,
  result: HTMLImageElement, diameter: number, hardness: number, restore: boolean, foreground?: Uint8Array) {
  const radius = diameter / 2;
  const falloff = radius * (1 - hardness / 100);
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
  // Canvas loses RGB under zero alpha. The cleaned foreground includes those
  // hidden pixels, while the original still supplies the opacity ceiling.
  if (target && foreground) {
    for (let i = 0, p = 0; i < foreground.length; i += 3, p += 4) {
      target[p] = foreground[i];
      target[p + 1] = foreground[i + 1];
      target[p + 2] = foreground[i + 2];
    }
  }
  const output = pixels(result);
  const base = output.data.slice();
  const coverage = new Float32Array(width * height);
  const sx = width / view.photo.width;
  const sy = height / view.photo.height;
  const points: Point[] = [];
  // A narrow stroke can miss every preview pixel center. Sample reduced
  // pixels along the edge, bounding work even on very large originals.
  const reduced = sx < 1 || sy < 1;
  const fringe = Math.hypot(1 / sx, 1 / sy);
  const samples = new Map<number, Float32Array>();

  // Only a single patch lives with the current gesture. Until it arrives,
  // avoid applying partial coverage to an already averaged edge.
  type Rect = [number, number, number, number];
  let waiting = reduced;
  let patch: { rect: Rect; bytes: Uint8Array; live: Uint8Array } | undefined;
  function patchRect(): Rect | undefined {
    if (!reduced) return;
    const [x, y] = points[0];
    const w = Math.min(768, view.photo.width, view.photo.height <= 768 ? Math.ceil(view.photo.width / 2) : Infinity);
    const h = Math.min(768, view.photo.height);
    const left = Math.max(0, Math.min(view.photo.width - w, Math.floor(x - w / 2)));
    const top = Math.max(0, Math.min(view.photo.height - h, Math.floor(y - h / 2)));
    return [left, top, w, h];
  }

  function supply(rect: Rect, buffer?: ArrayBuffer) {
    waiting = false;
    if (buffer?.byteLength === rect[2] * rect[3] * 2) {
      const bytes = new Uint8Array(buffer);
      patch = { rect, bytes, live: bytes.slice() };
    }
    // Replay movements made while the binary response was in flight.
    const queued = points.splice(0);
    for (const point of queued) segment(point);
  }

  function add(position: { x: number; y: number }) {
    segment(brushPoint(view, position, diameter));
  }

  function segment([x, y]: Point) {
    const [a, b] = points.at(-1) ?? [x, y];
    const dx = x - a, dy = y - b;
    const length2 = dx * dx + dy * dy;
    if (points.length && !length2) return;

    function distance(u: number, v: number) {
      const t = length2 ? Math.max(0, Math.min(1, (u * dx + v * dy) / length2)) : 0;
      return Math.sqrt((u - t * dx) ** 2 + (v - t * dy) ** 2);
    }

    function strength(d: number) {
      if (d > radius) return 0;
      return falloff ? Math.min(1, (radius - d) / falloff) : 1;
    }

    function sourceAlpha(col: number, row: number) {
      if (!patch) return;
      const { rect: [left, top, w, h], bytes, live } = patch;
      // Same f32 thumbnail boundaries and per-source-pixel rounding as Rust.
      const fx = Math.fround(view.photo.width / width), fy = Math.fround(view.photo.height / height);
      const startX = Math.fround(col * fx), startY = Math.fround(row * fy);
      const x0 = Math.ceil(startX), y0 = Math.ceil(startY);
      const x1 = Math.min(view.photo.width, Math.ceil(Math.fround(startX + fx)));
      const y1 = Math.min(view.photo.height, Math.ceil(Math.fround(startY + fy)));
      if (x0 < left || y0 < top || x1 > left + w || y1 > top + h) return;
      let sum = 0;
      for (let v = y0; v < y1; v++) {
        for (let u = x0; u < x1; u++) {
          const n = 2 * ((v - top) * w + u - left);
          const weight = strength(distance(u + .5 - a, v + .5 - b));
          const end = restore ? bytes[n + 1] : 0;
          const value = Math.round(bytes[n] + (end - bytes[n]) * weight);
          live[n] = restore ? Math.max(value, live[n]) : Math.min(value, live[n]);
          sum += live[n];
        }
      }
      return Math.round(sum / ((x1 - x0) * (y1 - y0)));
    }

    function area(i: number, col: number, row: number) {
      const x0 = Math.ceil(col / sx), y0 = Math.ceil(row / sy);
      const cols = Math.ceil((col + 1) / sx) - x0, rows = Math.ceil((row + 1) / sy) - y0;
      const w = Math.min(16, cols), h = Math.min(16, rows);
      let cell = samples.get(i);
      let total = 0;
      for (let j = 0; j < h; j++) {
        for (let k = 0; k < w; k++) {
          const n = j * w + k;
          const weight = strength(distance(x0 + (k + .5) * cols / w - a, y0 + (j + .5) * rows / h - b));
          if (weight && !cell && samples.size < 16384) {
            cell = new Float32Array(w * h);
            // Retain subpixel overlap for up to 16 MiB of sample data.
            samples.set(i, cell);
          }
          if (cell) {
            cell[n] = Math.max(cell[n], weight);
            total += cell[n];
          } else total += weight;
        }
      }
      return total / (w * h);
    }

    // Visit only the new segment, clipped to the preview.
    const left = Math.max(0, Math.floor((Math.min(x, a) - radius) * sx) - 1);
    const top = Math.max(0, Math.floor((Math.min(y, b) - radius) * sy) - 1);
    const right = Math.min(width, Math.ceil((Math.max(x, a) + radius) * sx) + 1);
    const bottom = Math.min(height, Math.ceil((Math.max(y, b) + radius) * sy) + 1);
    for (let row = top; row < bottom; row++) {
      const v = (row + .5) / sy - b;
      for (let col = left; col < right; col++) {
        const i = row * width + col;
        if (coverage[i] === 1) continue;
        const u = (col + .5) / sx - a;
        const d = distance(u, v);
        if (d > radius + fringe) continue;
        const partial = reduced && d + fringe > radius - falloff;
        const p = i * 4;
        if (partial) {
          if (waiting) continue;
          const alpha = sourceAlpha(col, row);
          if (alpha !== undefined) {
            output.data[p + 3] = alpha;
            if (target && alpha > base[p + 3]) {
              output.data.set(target.subarray(p, p + 3), p);
            }
            continue;
          }
        }
        const weight = partial ? area(i, col, row) : strength(d);
        if (weight <= coverage[i]) continue;
        coverage[i] = weight;
        if (weight === 1) samples.delete(i);

        // Interpolate premultiplied colors once from the pre-stroke pixels.
        const from = base[p + 3] * (1 - weight);
        const to = (target?.[p + 3] ?? 0) * weight;
        output.data[p + 3] = Math.round(from + to);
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
  return { layer, points, add, patchRect, supply };
}
