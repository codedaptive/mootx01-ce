import { atlasDisplayName } from "../atlas/atlasDisplayName.mjs";
import { areaArrive } from "./areaArrive.mjs";
import { areaHeat } from "./areaHeat.mjs";
import { areaInspector } from "./areaInspector.mjs";
import { areaLayoutRooms } from "./areaLayoutRooms.mjs";
import { areaRoomBridges } from "./areaRoomBridges.mjs";
import { areaStatus } from "./areaStatus.mjs";

// How many rooms of a wing's largest the inspector lists.
const LARGEST = 8;

// Draws one wing's rooms from its level=wing payload: areaLayoutRooms packs
// them inside the wing's floor (largest at the centre, one-drawer rooms as the
// outer halo), and each becomes an orb in the wing's run of slots: size its
// area, colour and float its recency, hatched when its name is withheld. At
// most the wing's roomCount rooms are drawn (its slots). Each room model gains
// its wing, estate, slot, run key (estate and room id, in memory only),
// withheld flag and resting orb opacity. A waiting place may now arrive.
export function areaApplyRooms(s, wing, data) {
  const E = wing.estate;
  const rows = (Array.isArray(data.rooms) ? data.rooms : []).slice(0, wing.roomCount);
  const rooms = areaLayoutRooms(wing, rows, E.nowMs);
  const geo = s.roomPoints.geometry;
  const pos = geo.getAttribute("position"), size = geo.getAttribute("aSize");
  const color = geo.getAttribute("aColor"), style = geo.getAttribute("aStyle");
  rooms.forEach((room, i) => {
    Object.assign(room, { wing, estate: E, slot: wing.roomOffset + i, key: E.id + "|" + room.id,
      withheld: atlasDisplayName(room.data, "room").withheld, rest: 0.35 + 0.65 * Math.max(room.u, 0.15),
      loading: false, failed: false });
    const heat = areaHeat(room.u);
    pos.setXYZ(room.slot, room.x, room.y, room.z);
    size.setX(room.slot, room.r * 0.92);
    color.setXYZ(room.slot, heat[0], heat[1], heat[2]);
    style.setXY(room.slot, room.withheld ? 1 : 0, room.rest);
  });
  for (const attr of [pos, size, color, style]) {
    attr.addUpdateRange(wing.roomOffset * attr.itemSize, rooms.length * attr.itemSize);
    attr.needsUpdate = true;
  }
  wing.rooms = rooms;
  wing.roomById = new Map(rooms.map((r) => [r.id, r]));
  wing.roomBridges = Array.isArray(data.roomBridges) ? data.roomBridges : [];
  wing.largest = rooms.slice().sort((a, b) => (b.data.drawerCount | 0) - (a.data.drawerCount | 0)).slice(0, LARGEST);
  s.roomsFilled += rooms.length;
  s.wingsSettled++;
  if (s.sel && s.sel.kind === "wing" && s.sel.wing === wing) {
    areaRoomBridges(s, wing);
    areaInspector(s);
  }
  if (s.pending) areaArrive(s);
  s.lodDirty = s.labelsDirty = true;
  areaStatus(s);
}
