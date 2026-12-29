// A stable hue per community id: FNV-1a of the id's text picks the hue, at
// fixed saturation 0.62 and lightness 0.6. Returns [r, g, b], each 0 to 1.
export function atlasCommunityRgb(id) {
  let hash = 0x811c9dc5;
  for (const ch of String(id)) hash = Math.imul(hash ^ ch.codePointAt(0), 0x01000193) >>> 0;
  return hsl(hash / 4294967296, 0.62, 0.6);
}

function hsl(h, s, l) {
  const f = (n) => {
    const k = (n + h * 12) % 12;
    return l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
  };
  return [f(0), f(8), f(4)];
}
