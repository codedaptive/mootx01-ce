import { atlasTier } from "./atlasTier.mjs";

// Fail closed: only the normal and elevated tiers may show a name, so a
// restricted, secret or unrecognised sensitivity is withheld.
export function atlasWithheld(sensitivity) {
  const tier = atlasTier(sensitivity);
  return tier !== "normal" && tier !== "elevated";
}
