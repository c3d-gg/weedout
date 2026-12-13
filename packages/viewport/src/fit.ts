type Size = { width: number; height: number };

/** Uniform scale for a photo and viewport with positive dimensions. */
export function fitScale(photo: Size, viewport: Size): number {
  return Math.min(viewport.width / photo.width, viewport.height / photo.height);
}

type Point = { x: number; y: number };
// All viewport positions are CSS pixels. Only the renderer scales the backing store.
export type View = Point & { photo: Size; viewport: Size; scale: number };

export function fit(photo: Size, viewport: Size): View {
  const scale = fitScale(photo, viewport);
  return { photo, viewport, scale,
    x: (viewport.width - photo.width * scale) / 2,
    y: (viewport.height - photo.height * scale) / 2 };
}

export function imagePoint(view: View, point: Point): Point {
  return { x: (point.x - view.x) / view.scale, y: (point.y - view.y) / view.scale };
}

export function zoomAt(view: View, point: Point, factor: number): View {
  const anchor = imagePoint(view, point);
  const scale = view.scale * factor;
  return { ...view, scale, x: point.x - anchor.x * scale, y: point.y - anchor.y * scale };
}

export function pan(view: View, delta: Point): View {
  return { ...view, x: view.x + delta.x, y: view.y + delta.y };
}

export function resize(view: View, viewport: Size): View {
  const centre = imagePoint(view, { x: view.viewport.width / 2, y: view.viewport.height / 2 });
  const scale = view.scale * fitScale(view.photo, viewport) / fitScale(view.photo, view.viewport);
  return { ...view, viewport, scale,
    x: viewport.width / 2 - centre.x * scale, y: viewport.height / 2 - centre.y * scale };
}

export function divider(x: number, width: number): number {
  return Math.max(0, Math.min(1, x / width));
}
