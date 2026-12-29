import { atlasGraphPath } from "../atlas/atlasGraphPath.mjs";
import { areaPumpWings } from "./areaPumpWings.mjs";
import { areaStatus } from "./areaStatus.mjs";

// Loads one wing's level=wing payload (from the run's cache when fetched
// before) and queues it for areaFrame to apply, a few per frame. A failure
// counts the wing as settled, leaves its floor without rooms and shows one
// status line; the stream goes on with the next wing.
export function areaFetchWing(s, wing) {
  const key = wing.estate.id + "|" + wing.id;
  const cached = s.wingCache.get(key);
  if (cached) {
    s.applyQueue.push({ wing, data: cached });
    return;
  }
  const gen = s.gen;
  s.wingInflight++;
  s.deps.fetchJSON(atlasGraphPath(wing.estate.id, "wing", wing.id), s.abort.signal).then((data) => {
    s.wingCache.set(key, data);
    if (!s.alive || gen !== s.gen) return;
    s.wingInflight--;
    s.applyQueue.push({ wing, data });
    areaPumpWings(s);
  }, (e) => {
    if (!s.alive || gen !== s.gen || e.name === "AbortError") return;
    s.wingInflight--;
    s.wingsSettled++;
    s.message = "The rooms of a wing could not be read; the map shows what loaded.";
    areaStatus(s);
    areaPumpWings(s);
  });
}
