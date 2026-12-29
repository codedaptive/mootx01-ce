// True when a wire drawer carries a tombstonedTs (the wire omits it on a live drawer).
export function atlasTombstoned(drawer) {
  return typeof drawer.tombstonedTs === "string" && drawer.tombstonedTs.length > 0;
}
