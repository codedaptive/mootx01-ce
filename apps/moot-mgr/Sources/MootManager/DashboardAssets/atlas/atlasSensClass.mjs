import { atlasTier } from "./atlasTier.mjs";

const CLASS = Object.freeze({ normal: 0, elevated: 1, restricted: 2, secret: 3, unknown: 2 });

// The redaction style the shaders draw: 0 plain, 1 elevated rim, 2 hatched
// (restricted, and every withheld item without a known tier), 3 blackout
// (secret). A drawer carries a tier; a wing or room carries only `hidden`, so
// a container is plain only when it is `hidden: false`. `hidden: true` is at
// least hatched whatever the tier: the same rule as atlasDisplayName.
export function atlasSensClass(item) {
  const cls = item.sensitivity != null ? CLASS[atlasTier(item.sensitivity)] : item.hidden === false ? 0 : 2;
  return item.hidden === true ? Math.max(2, cls) : cls;
}
