import { atlasDisplayName } from "./atlasDisplayName.mjs";
import { atlasGraphPath } from "./atlasGraphPath.mjs";
import { atlasStatus } from "./atlasStatus.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Fetches level=wings for island I and queues it to apply on a frame. A
// failure shows one status line (no path: it carries ids) and leaves the map as it is.
export function atlasFetchWings(a, I) {
  const gen = a.generation;
  a.deps.fetchJSON(atlasGraphPath(I.id, "wings"), I.abort.signal).then((g) => {
    I.cache.wings = g;
    if (!a.alive || gen !== a.generation) return;
    a.applyQueue.push({ kind: "wings", I, g });
    atlasWake(a);
  }, (e) => {
    if (e.name === "AbortError" || !a.alive || gen !== a.generation) return;
    a.failures++;
    atlasStatus(a, "Could not load the districts of " + atlasDisplayName(I.info, "estate").text + ".");
  });
}
