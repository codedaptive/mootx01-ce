import { atlasInset } from "./atlasInset.mjs";
import { atlasShelfCell } from "./atlasShelfCell.mjs";
import { atlasShelfGrid } from "./atlasShelfGrid.mjs";
import { atlasShelfOrder } from "./atlasShelfOrder.mjs";
import { atlasSquarify } from "./atlasSquarify.mjs";

// An open room's floor plan (R-361). room, chestGroups and drawers are the
// level=room payload's rows; rect is the floor plate. Each chest group is one
// unnamed region, its area proportional to its drawerCount (raised to its
// loaded drawers, at least 1); the drawers with no chestGroupId (or one the
// payload does not list) share the room's own region, whose weight is the
// room's drawers outside its groups. With several regions each gets a gutter.
// Each region's loaded drawers fill its shelf grid in createdTs order.
// Returns { regions: [{ groupId (null for the room's own), hidden, tile, inner,
// grid, members }], pos (x, z per drawer), cell (shelf cell size per drawer) }:
// tile is the region's squarified share of rect, inner the shelf rect inside
// it, members the drawer indices in shelf order. A group is hidden unless it is
// `hidden: false` (fail closed).
export function atlasRoomShelves(room, chestGroups, drawers, rect) {
  const slot = new Map(chestGroups.map((group, k) => [group.id, k]));
  const members = Array.from({ length: chestGroups.length + 1 }, () => []);
  drawers.forEach((drawer, i) => members[slot.get(drawer.chestGroupId) ?? chestGroups.length].push(i));
  const grouped = chestGroups.reduce((sum, group) => sum + (group.drawerCount || 0), 0);
  const specs = chestGroups.map((group, k) => ({ groupId: group.id, hidden: group.hidden !== false,
    weight: Math.max(1, group.drawerCount || 0, members[k].length), members: members[k] }));
  const own = members[chestGroups.length];
  const ownWeight = Math.max(own.length, (room.drawerCount || 0) - grouped);
  if (ownWeight > 0 || !specs.length) {
    specs.push({ groupId: null, hidden: false, weight: Math.max(1, ownWeight), members: own });
  }
  const tiles = specs.length === 1 ? [rect]
    : atlasSquarify(specs.map((spec) => ({ key: spec.groupId ?? "", weight: spec.weight })), rect);
  const pos = new Float32Array(drawers.length * 2), cell = new Float32Array(drawers.length);
  const regions = specs.map((spec, k) => {
    const inner = specs.length === 1 ? rect : atlasInset(tiles[k], 0.04, 0.06);
    const grid = atlasShelfGrid(spec.members.length, spec.weight, inner);
    const order = atlasShelfOrder(spec.members.map((i) => drawers[i].createdTs));
    const sorted = Uint32Array.from(order, (j) => spec.members[j]);
    sorted.forEach((i, c) => {
      const at = atlasShelfCell(grid, c);
      pos[i * 2] = at.x;
      pos[i * 2 + 1] = at.z;
      cell[i] = Math.min(grid.cellW, grid.cellD);
    });
    return { groupId: spec.groupId, hidden: spec.hidden, tile: tiles[k], inner, grid, members: sorted };
  });
  return { regions, pos, cell };
}
