// The open drawer nearest the point, relative to its on-screen radius (at
// least 4 px), among layers faded in past 0.3; null when none is under it.
function pickDrawer(model, project, x, y) {
  let best = null, bestScore = Infinity;
  for (const layer of model.layers) {
    if (layer.fade < 0.3) continue;
    for (let i = 0; i < layer.n; i++) {
      const p = project(layer.pos[i * 3], layer.pos[i * 3 + 1], layer.pos[i * 3 + 2]);
      if (p.w <= 0) continue;
      const px = Math.max(4, layer.size[i] * model.kCss / p.w);
      const d = Math.hypot(p.x - x, p.y - y);
      if (d < px && d / px < bestScore) { bestScore = d / px; best = { kind: "drawer", layer, i }; }
    }
  }
  return best;
}

// What is under stage point (x, y) in css px, or null. model is { kCss,
// layers, wings }: kCss turns a world radius at clip depth w into r * kCss / w
// px; layers is an iterable of open rooms { fade, n, pos (x, y, z per
// drawer), size (world radius per drawer) }; wings are areaLayoutEstate wings
// with `rooms` (areaLayoutRooms) once loaded. project(x, y, z) is
// areaProject's { x, y, w } for the current camera. An open drawer under the
// point wins outright. Otherwise rooms beat wings (score 1 + distance share
// against 3 + share), and among rooms a small near one beats a big one; rooms
// are tried only in a wing at least 24 px wide that the point is close to, and
// never one of 4,000 px radius or more (the camera is inside it). Returns { kind:
// "drawer", layer, i }, { kind: "room", room, wing } or { kind: "wing", wing }.
export function areaPick(model, project, x, y) {
  const drawer = pickDrawer(model, project, x, y);
  if (drawer) return drawer;
  let best = null, bestScore = Infinity;
  for (const wing of model.wings) {
    const wp = project(wing.x, 0, wing.z);
    if (wp.w <= 0) continue;
    const wpx = wing.r * model.kCss / wp.w;
    const wd = Math.hypot(wp.x - x, wp.y - y);
    if (wing.rooms && wpx > 24 && wd < wpx * 1.3 + 20) {
      for (const room of wing.rooms) {
        const p = project(room.x, room.y, room.z);
        if (p.w <= 0) continue;
        const px = Math.max(3, room.r * model.kCss / p.w);
        const d = Math.hypot(p.x - x, p.y - y);
        const score = 1 + d / px + px / 10000;
        if (d < px && px < 4000 && score < bestScore) { bestScore = score; best = { kind: "room", room, wing }; }
      }
    }
    const share = wd / Math.max(4, wpx);
    if (share < 1 && 3 + share < bestScore) { bestScore = 3 + share; best = { kind: "wing", wing }; }
  }
  return best;
}
