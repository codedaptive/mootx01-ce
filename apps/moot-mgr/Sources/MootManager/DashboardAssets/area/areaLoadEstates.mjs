import { atlasGraphPath } from "../atlas/atlasGraphPath.mjs";
import { areaArrive } from "./areaArrive.mjs";
import { areaBuildWingLayer } from "./areaBuildWingLayer.mjs";
import { areaClearScene } from "./areaClearScene.mjs";
import { areaHome } from "./areaHome.mjs";
import { areaLayoutEstate } from "./areaLayoutEstate.mjs";
import { areaLayoutRow } from "./areaLayoutRow.mjs";
import { areaPumpWings } from "./areaPumpWings.mjs";
import { areaStatus } from "./areaStatus.mjs";
import { areaWingOrder } from "./areaWingOrder.mjs";

// Draws the shown estates from scratch (the mount, or an estate-chip change):
// a new generation, so every answer of the last one is dropped; level=wings
// for each shown estate (from the cache when fetched before), laid out in a
// row; the wing layer; the home view. Once every program has compiled off the
// main thread, the wings' rooms stream in (areaWingOrder) and a waiting place
// arrives. A failure shows one status line (no path: it carries ids).
export function areaLoadEstates(s) {
  s.gen++;
  if (s.abort) s.abort.abort();
  s.abort = new AbortController();
  areaClearScene(s);
  s.compiling = false;
  if (s.pending) s.pending.flown = false;
  const gen = s.gen, signal = s.abort.signal;
  s.message = "Loading wings…";
  areaHome(s, true);
  areaStatus(s);
  const wings = (id) => s.wingsCache.get(id) ||
    s.deps.fetchJSON(atlasGraphPath(id, "wings"), signal).then((p) => { s.wingsCache.set(id, p); return p; });
  Promise.all(s.shown.map(wings)).then((payloads) => {
    if (!s.alive || gen !== s.gen) return;
    s.estates = payloads.map((p, i) => areaLayoutEstate(s.rows.find((r) => r.id === s.shown[i]), p));
    s.extent = areaLayoutRow(s.estates);
    areaBuildWingLayer(s);
    areaHome(s, true);
    s.compiling = true;
    const ready = () => {
      if (!s.alive || gen !== s.gen) return;
      s.compiling = false;
      s.message = "";
      s.wingQueue = areaWingOrder(s.estates);
      s.wingsTotal = s.wingQueue.length;
      areaPumpWings(s);
      areaArrive(s);
      areaStatus(s);
    };
    s.renderer.compileAsync(s.scene, s.camera).then(ready, ready);
  }, (e) => {
    if (!s.alive || gen !== s.gen || e.name === "AbortError") return;
    s.message = "The wings of the shown estates could not be read.";
    areaStatus(s);
  });
}
