// The estate, wing, room and drawer a selection or pick lies in. item is null,
// { kind: "estate", estate }, { kind: "wing", wing }, { kind: "room", room,
// wing } or { kind: "drawer", layer, i } (areaPick's hits); each part is the
// run's model (estate, wing, room) or the drawer hit itself, null when absent.
export function areaChain(item) {
  if (!item) return { estate: null, wing: null, room: null, drawer: null };
  const drawer = item.kind === "drawer" ? item : null;
  const room = drawer ? item.layer.room : item.kind === "room" ? item.room : null;
  const wing = room ? room.wing : item.kind === "wing" ? item.wing : null;
  const estate = wing ? wing.estate : item.kind === "estate" ? item.estate : null;
  return { estate, wing, room, drawer };
}
