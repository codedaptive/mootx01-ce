// Shrinks a rect on every side by min(gutter, maxFraction * its short side),
// never to a negative size.
export function atlasInset(rect, gutter, maxFraction) {
  const g = Math.min(gutter, maxFraction * Math.min(rect.w, rect.d));
  return { x: rect.x + g, z: rect.z + g, w: Math.max(0, rect.w - 2 * g), d: Math.max(0, rect.d - 2 * g) };
}
