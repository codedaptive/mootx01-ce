import { atlasDisplayName } from "./atlasDisplayName.mjs";
import { atlasGraphPath } from "./atlasGraphPath.mjs";
import { atlasStatus } from "./atlasStatus.mjs";
import { atlasWake } from "./atlasWake.mjs";

// Opens room R: fetches its level=room payload and queues it to build on a
// frame. Resolves after the first frame that draws its drawers (or at once
// when it is already open, which marks it recently used).
export function atlasOpenRoom(a, R) {
  if (R.open) {
    a.budget.touch(R.budgetKey);
    return Promise.resolve();
  }
  const done = new Promise((resolve) => R.waiters.push(resolve));
  if (R.opening) return done;
  const I = R.wing.island;
  const gen = a.generation;
  R.opening = true;
  atlasStatus(a, "Opening " + atlasDisplayName(R.data, "room").text + "…");
  a.deps.fetchJSON(atlasGraphPath(I.id, "room", R.id), I.abort.signal).then((g) => {
    if (!a.alive || gen !== a.generation) return;
    a.applyQueue.push({ kind: "room", I, R, g });
    atlasWake(a);
  }, (e) => {
    if (!a.alive || gen !== a.generation) return;
    R.opening = false;
    for (const resolve of R.waiters.splice(0)) resolve();
    if (e.name === "AbortError") return;
    a.failures++;
    atlasStatus(a, "Could not open the room.");
  });
  return done;
}
