import { atlasConfig } from "./atlasConfig.mjs";
import { atlasOpenRoom } from "./atlasOpenRoom.mjs";
import { atlasPick } from "./atlasPick.mjs";
import { atlasScreenWidth } from "./atlasScreenWidth.mjs";

// After the camera rests: the room under the stage centre opens when it is at
// least atlasConfig.autoOpen.minPx wide on screen. This makes zoom continuous.
export function atlasAutoOpen(a) {
  a.autoTimer = 0;
  if (!a.alive || a.fly || a.down) return;
  const hit = atlasPick(a, a.width / 2, a.height / 2);
  if (!hit || hit.kind !== "room" || hit.R.open || hit.R.opening) return;
  const top = atlasConfig.plotH + hit.R.height;
  if (atlasScreenWidth(a, hit.R.rect, top) >= atlasConfig.autoOpen.minPx) atlasOpenRoom(a, hit.R);
}
