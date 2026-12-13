export function replacePreview(previous: string | undefined, png: ArrayBuffer): string {
  const url = URL.createObjectURL(new Blob([png], { type: 'image/png' }));
  if (previous) URL.revokeObjectURL(previous);
  return url;
}
