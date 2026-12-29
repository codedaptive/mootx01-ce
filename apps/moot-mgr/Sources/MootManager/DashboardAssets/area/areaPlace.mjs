// The start selection for a mount. rows are the hosted estates (GET
// /api/topology/estates); place is { estates: [ids], wing, room } or null.
// The shown estates are the place's estates that are hosted, in the rows'
// order; when none is, the primary row (else the first), and the place's wing
// and room are dropped, since they belong to an estate not shown. No rows: no
// estates.
export function areaPlace(rows, place) {
  const asked = new Set(place?.estates ?? []);
  const kept = rows.filter((r) => asked.has(r.id)).map((r) => r.id);
  if (kept.length) return { estates: kept, wing: place.wing ?? null, room: place.room ?? null };
  const primary = rows.find((r) => r.primary) ?? rows[0];
  return { estates: primary ? [primary.id] : [], wing: null, room: null };
}
