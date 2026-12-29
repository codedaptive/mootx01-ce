// "#rrggbb" → [r, g, b], each 0 to 1.
export function atlasHex(hex) {
  return [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
}
