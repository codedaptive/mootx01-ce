import { atlasConfig } from "./atlasConfig.mjs";
import { atlasShelfIndexAt } from "./atlasShelfIndexAt.mjs";

// What lies at ground point (x, z) at time t, with its current top height:
// { kind: "estate" | "wing" | "room" | "drawer", I, W?, R?, i?, top }, or null
// off every island. A drawer is a cell of an open room's region shelf.
export function atlasHitAt(a, x, z, t) {
  for (const I of a.islands.values()) {
    const r = I.rect;
    if (x < r.x || z < r.z || x >= r.x + r.w || z >= r.z + r.d) continue;
    const we = I.wingIndex ? I.wingIndex.at(x, z) : null;
    if (!we) return { kind: "estate", I, top: 0 };
    const W = I.wingById.get(we.key);
    const re = W.state === "loaded" ? W.roomIndex.at(x, z) : null;
    if (!re) return { kind: "wing", I, W, top: a.wingLayer.heightAt(W.slot, t) };
    const R = W.roomById.get(re.key);
    if (R.open) {
      for (const region of R.open.shelves.regions) {
        const k = atlasShelfIndexAt(region.grid, x, z);
        if (k >= 0) return { kind: "drawer", I, W, R, i: region.members[k], top: R.open.y + 0.01 };
      }
    }
    return { kind: "room", I, W, R, top: atlasConfig.plotH + a.roomLayer.heightAt(W.roomStart + R.local, t) };
  }
  return null;
}
