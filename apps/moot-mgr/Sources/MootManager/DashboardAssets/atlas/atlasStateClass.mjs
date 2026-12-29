import { atlasEncoding } from "./atlasEncoding.mjs";

const CLASS = new Map(Object.entries(atlasEncoding.state).flatMap(([cls, words]) => words.map((w) => [w, cls])));

// The glyph class of a drawer state word: "live", "pending", "contested",
// "ended" or "tombstoned". A tombstoned drawer is "tombstoned" whatever its
// word; an absent or unknown word has "ended".
export function atlasStateClass(state, tombstoned) {
  if (tombstoned) return "tombstoned";
  return CLASS.get(state) ?? "ended";
}
