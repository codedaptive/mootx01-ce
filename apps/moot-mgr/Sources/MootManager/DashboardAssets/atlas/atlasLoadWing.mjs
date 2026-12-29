import { atlasGraphPath } from "./atlasGraphPath.mjs";
import { atlasPumpWings } from "./atlasPumpWings.mjs";
import { atlasStatus } from "./atlasStatus.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Loads wing W's level=wing payload (from the island's cache when fetched
// before) and queues it to apply on a frame. A failure marks the wing
// "failed", wakes whoever waits on it, and shows one status line.
export function atlasLoadWing(a, W) {
  const I = W.island;
  const cached = I.cache.wing.get(W.id);
  W.state = "loading";
  if (cached) {
    a.applyQueue.push({ kind: "wing", I, W, g: cached });
    return;
  }
  a.inflight++;
  const gen = a.generation;
  a.deps.fetchJSON(atlasGraphPath(I.id, "wing", W.id), I.abort.signal).then((g) => {
    I.cache.wing.set(W.id, g);
    if (!a.alive || gen !== a.generation) return;
    a.inflight--;
    a.applyQueue.push({ kind: "wing", I, W, g });
    atlasPumpWings(a);
    atlasWake(a);
  }, (e) => {
    if (!a.alive || gen !== a.generation) return;
    a.inflight--;
    if (e.name === "AbortError") return;
    W.state = "failed";
    a.failures++;
    for (const resolve of W.waiters.splice(0)) resolve();
    atlasStatus(a, "Could not load the rooms of a district; the map shows what loaded.");
    atlasPumpWings(a);
  });
}
