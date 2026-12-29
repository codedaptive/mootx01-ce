import { atlasNum } from "./atlasNum.mjs";
import { atlasStatus } from "./atlasStatus.mjs";

// Once every island is drawn and no wing is queued, loading or waiting to
// apply, the status line says what stays undrawn, or clears.
export function atlasCheckRoomsDone(a) {
  if (a.roomsDone || a.inflight > 0 || a.wingQueue.length) return;
  if ([...a.islands.values()].some((I) => !I.ready)) return;
  if (a.applyQueue.some((job) => job.kind !== "room")) return;
  a.roomsDone = true;
  let deferred = 0;
  for (const I of a.islands.values()) for (const W of I.wings) if (W.state === "deferred") deferred++;
  atlasStatus(a, deferred
    ? atlasNum(a.roomsLoaded) + " rooms drawn; " + atlasNum(deferred) + " districts stay whole until focused (room cap)."
    : a.failures ? "Loaded with " + atlasNum(a.failures) + " failed request(s); the map shows what loaded." : "");
}
