// True when two picks name the same thing: same kind, island, wing, room and
// drawer index. Two nulls are the same.
export function atlasSameHit(p, q) {
  if (!p || !q) return p === q;
  return p.kind === q.kind && p.I === q.I && p.W === q.W && p.R === q.R && p.i === q.i;
}
