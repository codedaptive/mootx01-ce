import { areaArc } from "./areaArc.mjs";
import { areaArcBuffer } from "./areaArcBuffer.mjs";
import { areaArcMesh } from "./areaArcMesh.mjs";
import { areaDispose } from "./areaDispose.mjs";
import { areaPalette } from "./areaPalette.mjs";

const SEGS = 10;

// Draws the selected wing's room bridges (its level=wing payload's
// roomBridges, by room id), one arc per (room pair, edge type), brighter with
// more edges; wing null takes them away.
export function areaRoomBridges(s, wing) {
  areaDispose(s.roomBridges);
  s.roomBridges = null;
  s.roomBridgesWing = wing;
  if (!wing || !wing.rooms || !wing.roomBridges.length) return;
  let maxCount = 1;
  for (const b of wing.roomBridges) maxCount = Math.max(maxCount, b.edgeCount | 0);
  const buf = areaArcBuffer(wing.roomBridges.length * SEGS);
  for (const b of wing.roomBridges) {
    const a = wing.roomById.get(b.source), c = wing.roomById.get(b.target);
    if (!a || !c || a === c) continue;
    const f = Math.log1p(b.edgeCount | 0) / Math.log1p(maxCount);
    const tunnel = b.edgeType === "tunnel";
    const d = Math.hypot(c.x - a.x, c.z - a.z);
    areaArc(buf, [a.x, a.y, a.z], [c.x, c.y, c.z], d * 0.35 + 0.5, SEGS, tunnel ? areaPalette.tunnel : areaPalette.kgFact,
      tunnel ? 0.12 + 0.5 * f : 0.05 + 0.25 * f, 0, [-1, -1], 0);
  }
  s.roomBridges = areaArcMesh(s, buf);
  s.roomBridges.renderOrder = 3;
  s.scene.add(s.roomBridges);
}
