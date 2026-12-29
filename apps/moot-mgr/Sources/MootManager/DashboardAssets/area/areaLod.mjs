import { areaCloseRoom } from "./areaCloseRoom.mjs";
import { areaConfig } from "./areaConfig.mjs";
import { areaLoadRoom } from "./areaLoadRoom.mjs";
import { areaRoomPlan } from "./areaRoomPlan.mjs";

// The on-screen rooms large enough to open: those in a wing at least the
// budget's minimum on screen, each itself at least that radius and inside the
// stage. A room whose fetch failed is not asked for again in this generation.
function candidates(s) {
  const minPx = areaConfig.roomBudget.minScreenPx;
  const out = [];
  const cand = (room, screenPx) => ({ key: room.key, screenPx, room, pinned: room === s.pinned,
    cost: Math.min(areaConfig.roomDrawerCap, room.data.drawerCount | 0) });
  for (const wing of s.wingList) {
    if (!wing.rooms) continue;
    const wp = s.project(wing.x, 0, wing.z);
    if (wp.w <= 0) continue;
    const wpx = wing.r * s.kCss / wp.w;
    if (wpx < minPx || wp.x < -wpx || wp.x > s.W + wpx || wp.y < -wpx * 1.5 || wp.y > s.H + wpx * 1.5) continue;
    for (const room of wing.rooms) {
      if (room.failed) continue;
      const p = s.project(room.x, room.y, room.z);
      if (p.w <= 0) continue;
      const px = room.r * s.kCss / p.w;
      if (px < minPx || p.x < -px || p.x > s.W + px || p.y < -px || p.y > s.H + px) continue;
      out.push(cand(room, px));
    }
  }
  if (s.pinned && !s.pinned.failed && !out.some((c) => c.pinned)) out.push(cand(s.pinned, 0));
  return out;
}

// Decides which rooms are open: areaRoomPlan's pick of the on-screen rooms
// within the budget, the pinned room (the one the user selected) first. Opens
// what is missing, at most areaConfig.roomFetches at a time; aborts fetches
// no longer wanted; closes rooms that fell out, least recently used first,
// while more than layerKeep are open or they hold more than drawerCap drawers.
export function areaLod(s, now) {
  if (!s.estates.length) return;
  const cands = candidates(s);
  const keep = areaRoomPlan(cands, areaConfig.roomBudget);
  const keepSet = new Set(keep);
  const byKey = new Map(cands.map((c) => [c.key, c.room]));
  for (const key of keep) {
    const layer = s.layers.get(key);
    if (layer) { layer.lastUsed = now; continue; }
    if (!s.roomInflight.has(key) && s.roomInflight.size < areaConfig.roomFetches) areaLoadRoom(s, byKey.get(key));
  }
  for (const [key, ctl] of s.roomInflight) if (!keepSet.has(key)) { ctl.abort(); s.roomInflight.delete(key); }
  let total = 0;
  for (const layer of s.layers.values()) total += layer.n;
  const spare = [...s.layers.values()].filter((l) => !keepSet.has(l.room.key)).sort((a, b) => a.lastUsed - b.lastUsed);
  while (spare.length && (s.layers.size > areaConfig.layerKeep || total > areaConfig.drawerCap)) {
    const layer = spare.shift();
    total -= layer.n;
    areaCloseRoom(s, layer);
  }
  // A wanted room is still loading or waiting for a fetch slot: look again soon.
  if (keep.some((k) => !s.layers.has(k))) s.lodDirty = true;
}
