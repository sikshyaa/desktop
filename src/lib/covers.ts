// Every subject gets a stable exercise-book cover colour derived from its
// name, so children can find "the blue book" without reading.

const COVERS = [
  "#2f5d8a", // blue
  "#3f7d4e", // green
  "#b23a2e", // red
  "#6b4e8c", // purple
  "#a85a1c", // orange
  "#2e7d7a", // teal
  "#7a5230", // brown
  "#a8406a", // pink
];

export function coverColor(name: string): string {
  let h = 0;
  for (const ch of name.toLowerCase()) h = (h * 31 + ch.codePointAt(0)!) >>> 0;
  return COVERS[h % COVERS.length];
}

/** Class books cycle through the covers in order, so neighbours differ. */
export function classColor(n: number): string {
  return COVERS[(n + COVERS.length - 1) % COVERS.length];
}
