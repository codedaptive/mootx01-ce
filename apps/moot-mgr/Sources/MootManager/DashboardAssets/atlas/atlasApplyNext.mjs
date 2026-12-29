import { atlasApplyWing } from "./atlasApplyWing.mjs";
import { atlasApplyWings } from "./atlasApplyWings.mjs";
import { atlasBuildRoom } from "./atlasBuildRoom.mjs";

// Applies the oldest queued payload (one per frame, so no frame does more than
// one payload's layout and buffer fill). A job of an island no longer shown is dropped.
export function atlasApplyNext(a) {
  const job = a.applyQueue.shift();
  if (!job || a.islands.get(job.I.id) !== job.I) return;
  if (job.kind === "wings") atlasApplyWings(a, job.I, job.g);
  else if (job.kind === "wing") atlasApplyWing(a, job.W, job.g);
  else atlasBuildRoom(a, job.R, job.g);
}
