// The v4 level request: /api/graph?estate=<id>&level=wings|wing|room[&focus=<id>].
// The atlas never asks for level=full.
export function atlasGraphPath(estateId, level, focus) {
  const path = "/api/graph?estate=" + encodeURIComponent(estateId) + "&level=" + level;
  return focus == null ? path : path + "&focus=" + encodeURIComponent(focus);
}
