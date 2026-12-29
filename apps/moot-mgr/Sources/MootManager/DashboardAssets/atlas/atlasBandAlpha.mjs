import { atlasEncoding } from "./atlasEncoding.mjs";

const ALPHA = new Map(atlasEncoding.confidence.map((band) => [band.name, band.alpha]));

// The fact ring's alpha for a drawer's confidence word. An unknown or absent
// word reads as "null" (0.25), faint but visible.
export function atlasBandAlpha(confidence) {
  return ALPHA.get(confidence) ?? 0.25;
}
