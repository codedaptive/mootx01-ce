import { areaSelect } from "./areaSelect.mjs";

// Brings a mount's place into view as the map loads. Once the wings are laid
// out, the place's wing (in the first shown estate that has it) is selected
// and flown to; once that wing's rooms are drawn, the place's room is selected,
// which pins it so the room plan opens it. A wing no shown estate has, or a
// room its wing does not hold, drops the place.
export function areaArrive(s) {
  const p = s.pending;
  if (!p) return;
  const wing = s.estates.map((E) => E.wingById.get(p.wing)).find(Boolean);
  if (!wing) { s.pending = null; return; }
  if (!p.flown) {
    p.flown = true;
    areaSelect(s, { kind: "wing", wing }, true);
  }
  if (!p.room) { s.pending = null; return; }
  if (!wing.rooms) return;
  const room = wing.roomById.get(p.room);
  s.pending = null;
  if (room) areaSelect(s, { kind: "room", room, wing }, true);
}
