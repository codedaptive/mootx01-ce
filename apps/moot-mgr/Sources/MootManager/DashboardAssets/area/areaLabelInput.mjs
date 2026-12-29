// The view atlasLabelPlan reads, built from the shown estates (areaLayoutEstate
// models whose wings carry `rooms`, the areaLayoutRooms list, once loaded).
// pxOf(kind, model) is the on-screen width in css px of a "wing" or "room"
// model. Keys are ids, which stay in memory: atlasLabelPlan puts only display
// names in a label's text, and none for a withheld wing or room.
export function areaLabelInput(estates, pxOf) {
  const view = { estates: [], wings: [], rooms: [] };
  for (const e of estates) {
    view.estates.push({ key: e.id, item: e.row });
    for (const wing of e.wings) {
      const loaded = Array.isArray(wing.rooms);
      view.wings.push({ key: wing.id, item: wing.data, px: pxOf("wing", wing), loaded });
      if (!loaded) continue;
      for (const room of wing.rooms) view.rooms.push({ key: room.id, item: room.data, px: pxOf("room", room), wingKey: wing.id });
    }
  }
  return view;
}
