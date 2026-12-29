// Shelf order of a room's drawers: the wire sends them representative first,
// then by centrality, not in filing order, so the shelf sorts by createdTs.
// Returns indices into createdTs; unparseable or absent times go last and ties
// keep input order.
export function atlasShelfOrder(createdTs) {
  const times = createdTs.map((ts) => Date.parse(ts));
  return Uint32Array.from(createdTs, (_, i) => i).sort((a, b) => {
    const fa = Number.isFinite(times[a]), fb = Number.isFinite(times[b]);
    if (fa !== fb) return fa ? -1 : 1;
    return (fa ? times[a] - times[b] : 0) || a - b;
  });
}
