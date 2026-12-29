import { areaPack } from "./areaPack.mjs";
import { areaSunflower } from "./areaSunflower.mjs";

// Share of a region's packed radius it draws, so neighbouring regions keep a
// visible gap between their rims.
const GUTTER = 0.94;

// Newest first by lastActiveTs (an absent or unparsable time is oldest), ties
// by input index.
function newestFirst(drawers, members) {
  const at = (i) => { const ms = Date.parse(drawers[i].lastActiveTs); return Number.isFinite(ms) ? ms : -Infinity; };
  return members.slice().sort((a, b) => (at(b) - at(a)) || (a - b));
}

// An open room's plate (R-361): its chest groups as unnamed packed regions.
// room is an areaLayoutRooms room ({ id, r, x, z }); chestGroups and drawers
// are its level=room payload's rows. There is a region for each chest group
// of this room that holds a loaded drawer, and one more (id null, hidden
// false) for the drawers whose chestGroupId is absent or not one of those
// groups. A region's area is proportional to its group's drawerCount (raised
// to its loaded drawers); the loose region's to its loaded drawers. Regions
// are packed largest first (ties by id, the loose region last) and scaled to
// fill room.r * 0.9 around (room.x, room.z). A group is hidden unless it is
// `hidden: false` (fail closed). Each drawer sits in a sunflower inside its own
// region, the newest nearest the centre. Returns { regions: [{ id, hidden, x, z,
// r }], pos: x, z per drawer in input order, spacing: the smallest region's
// drawer spacing, r * sqrt(pi / n), which sizes the glyphs }.
export function areaLayoutChests(room, chestGroups, drawers) {
  const groups = new Map(chestGroups.filter((g) => g.roomId === room.id).map((g) => [g.id, { group: g, members: [] }]));
  const loose = [];
  drawers.forEach((d, i) => (groups.get(d.chestGroupId)?.members ?? loose).push(i));
  const specs = [...groups.values()].filter((s) => s.members.length).map(({ group, members }) => ({
    id: group.id, hidden: group.hidden !== false, members,
    r: Math.sqrt(Math.max(members.length, group.drawerCount | 0)),
  }));
  if (loose.length) specs.push({ id: null, hidden: false, members: loose, r: Math.sqrt(loose.length) });
  specs.sort((a, b) => (b.r - a.r) || (a.id === null) - (b.id === null) || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
  const plateR = room.r * 0.9;
  const scale = plateR / (areaPack(specs) || 1);
  const pos = new Float32Array(drawers.length * 2);
  let spacing = specs.length ? Infinity : plateR * Math.sqrt(Math.PI);
  const regions = specs.map((s) => {
    const region = { id: s.id, hidden: s.hidden, x: room.x + s.x * scale, z: room.z + s.y * scale, r: s.r * scale * GUTTER };
    const n = s.members.length;
    newestFirst(drawers, s.members).forEach((i, rank) => {
      const p = areaSunflower(rank, n, region.r);
      pos[i * 2] = region.x + p.x;
      pos[i * 2 + 1] = region.z + p.y;
    });
    spacing = Math.min(spacing, region.r * Math.sqrt(Math.PI / n));
    return region;
  });
  return { regions, pos, spacing };
}
