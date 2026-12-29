import { atlasRecency } from "../atlas/atlasRecency.mjs";
import { areaDrawerStyle } from "./areaDrawerStyle.mjs";
import { areaPalette } from "./areaPalette.mjs";

// The grey of a drawer in no community, or alone in its community here.
const LONE = [0.28, 0.29, 0.36];

// A stable hue in [0, 1) for a community id (FNV-1a over its text), so a
// community keeps its colour across rooms and mounts.
function hue(id) {
  let h = 0x811c9dc5;
  for (const ch of String(id)) h = Math.imul(h ^ ch.charCodeAt(0), 0x01000193) >>> 0;
  return h / 4294967296;
}

function hsl(h, sat, l) {
  const k = (n) => (n + h * 12) % 12;
  const a = sat * Math.min(l, 1 - l);
  const f = (n) => l - a * Math.max(-1, Math.min(k(n) - 3, Math.min(9 - k(n), 1)));
  return [f(0), f(8), f(4)];
}

// An open room's per-drawer GPU data from its wire drawers and areaLayoutChests
// plan: pos (x, y, z: on the room's plate), size (a world radius that grows
// with the drawer's facts, never past its spacing), col (trust colour lit by
// recency against the snapshot's now), commCol (the communities overlay: a hue
// per community holding two or more drawers here), style (areaDrawerStyle's
// mode and opacity: the withheld glyph wins), idIndex (drawer id → index, in
// memory only), and each drawer's tunnel and fact-bond degree (areaRoomEdges).
export function areaDrawerBuffers(room, drawers, plan) {
  const n = drawers.length, y = room.y + 0.02, spacing = plan.spacing;
  const pos = new Float32Array(n * 3), size = new Float32Array(n), col = new Float32Array(n * 3);
  const commCol = new Float32Array(n * 3), style = new Float32Array(n * 2), idIndex = new Map();
  const members = new Map();
  for (const d of drawers) if (d.communityId) members.set(d.communityId, (members.get(d.communityId) || 0) + 1);
  drawers.forEach((d, i) => {
    pos[i * 3] = plan.pos[i * 2];
    pos[i * 3 + 1] = y;
    pos[i * 3 + 2] = plan.pos[i * 2 + 1];
    const lum = 0.35 + 0.65 * atlasRecency(Date.parse(d.lastActiveTs), room.estate.nowMs);
    const t = areaPalette.trustRgb(d.trust);
    col.set([t[0] * lum, t[1] * lum, t[2] * lum], i * 3);
    commCol.set((members.get(d.communityId) || 0) > 1 ? hsl(hue(d.communityId), 0.75, 0.6) : LONE, i * 3);
    size[i] = Math.min(spacing * 0.95, spacing * 0.44 * (1 + 0.32 * Math.log2(1 + (d.factCount | 0))));
    const st = areaDrawerStyle(d);
    style[i * 2] = st.mode;
    style[i * 2 + 1] = st.opacity;
    idIndex.set(d.id, i);
  });
  return { pos, size, col, commCol, style, idIndex, tunnelDeg: new Uint16Array(n), kgDeg: new Uint16Array(n) };
}
