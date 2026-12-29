// Projects world point (x, y, z) through a camera's projection-view matrix
// (its 16 column-major elements) into stage css px of a W x H stage. Writes
// and returns out { x, y, w }: w is the clip w (the view depth), so a world
// radius r spans r * kCss / w px; w <= 0 is behind the camera.
export function areaProject(e, W, H, x, y, z, out) {
  const w = e[3] * x + e[7] * y + e[11] * z + e[15];
  const cx = e[0] * x + e[4] * y + e[8] * z + e[12];
  const cy = e[1] * x + e[5] * y + e[9] * z + e[13];
  out.w = w;
  out.x = (cx / w * 0.5 + 0.5) * W;
  out.y = (-cy / w * 0.5 + 0.5) * H;
  return out;
}
