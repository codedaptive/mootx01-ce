// The sensitivity tier of an atlas item. A snapshot spells tiers as words
// (NeuronKit's TopologyWireSpelling); LocusKit stores them as raw numbers.
// Both spellings are accepted; any other value, the string "32" included, is
// "unknown" so that callers can fail closed on it.
const TIERS = new Map([
  ["normal", "normal"], ["elevated", "elevated"], ["restricted", "restricted"], ["secret", "secret"],
  [0, "normal"], [16, "elevated"], [32, "restricted"], [48, "secret"],
]);

export function atlasTier(sensitivity) {
  return TIERS.get(sensitivity) ?? "unknown";
}
