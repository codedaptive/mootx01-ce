// Background load order for wing payloads: wing keys by drawer count
// descending, equal counts by key ascending (code-unit order).
export function atlasWingLoadOrder(wings) {
  return [...wings]
    .sort((a, b) => b.drawerCount - a.drawerCount || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0))
    .map((wing) => wing.key);
}
