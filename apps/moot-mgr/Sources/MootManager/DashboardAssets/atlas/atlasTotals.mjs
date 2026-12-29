// Drawer, room and wing totals of the given estate rows (GET
// /api/topology/estates); a pending row's absent counts add nothing.
export function atlasTotals(estates) {
  const totals = { drawers: 0, rooms: 0, wings: 0 };
  for (const info of estates) {
    totals.drawers += info.drawerCount || 0;
    totals.rooms += info.roomCount || 0;
    totals.wings += info.wingCount || 0;
  }
  return totals;
}
