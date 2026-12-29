import { atlasDate } from "./atlasDate.mjs";
import { atlasDisplayName } from "./atlasDisplayName.mjs";
import { atlasDrawerIdText } from "./atlasDrawerIdText.mjs";
import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasEstateRows } from "./atlasEstateRows.mjs";
import { atlasNum } from "./atlasNum.mjs";
import { atlasPath } from "./atlasPath.mjs";
import { atlasTombstoned } from "./atlasTombstoned.mjs";
import { atlasTrustedFdcCode } from "./atlasTrustedFdcCode.mjs";
import { atlasWithheld } from "./atlasWithheld.mjs";

// The server's per-room edge cap (the room level's edgeLimit).
const EDGE_CAP = 12000;
const TRUST = new Set(atlasEncoding.trust.map((t) => t.name));
const STATE = new Set(Object.values(atlasEncoding.state).flat());
const CONFIDENCE = new Set(atlasEncoding.confidence.map((c) => c.name));
const word = (set, value) => (set.has(value) ? value : "n/a");

// Tooltip and inspector text { title, rows: [[key, value]] } for a subject
// { kind, estate, wing?, room?, drawer?, deferred?, open?, edgeLines? }: kind
// "estate", "wing", "room" or "drawer"; estate is its estates row, wing, room
// and drawer their wire rows; deferred marks a wing whose rooms wait for focus
// (the room cap); open is { loaded, edges } for an open room; edgeLines are a
// drawer's atlasDrawerEdgeLines. Every name comes from atlasDisplayName or
// atlasPath; an enum shows only a word the wire defines.
export function atlasDescribe(subject) {
  const { kind, estate, wing, room } = subject;
  if (kind === "estate") return { title: atlasDisplayName(estate, "estate").text, rows: atlasEstateRows(estate) };
  if (kind === "drawer") return describeDrawer(subject);
  const data = kind === "wing" ? wing : room;
  const shown = atlasDisplayName(data, kind);
  const rows = [];
  if (kind === "room") rows.push(["path", atlasPath(estate, wing, room)]);
  rows.push(["name", shown.withheld ? "withheld" : shown.name ? "shown" : "none"]);
  rows.push(kind === "wing" ? ["rooms", atlasNum(data.roomCount)] : ["chest groups", atlasNum(data.chestGroupCount)]);
  rows.push(["drawers", atlasNum(data.drawerCount)], ["tunnels", atlasNum(data.tunnelCount)],
    ["facts", atlasNum(data.kgFactCount)], ["created", atlasDate(data.createdTs)], ["last active", atlasDate(data.lastActiveTs)]);
  if (subject.deferred) rows.push(["rooms drawn", "not yet (room cap): focus to load"]);
  if (subject.open) rows.push(...openRows(subject.open, data));
  return { title: shown.text, rows };
}

// Three true cases for the edges: the server's cap was hit; only some drawers
// are loaded, so only edges among them came back; or the room is whole.
function openRows(open, room) {
  const total = Math.max(room.drawerCount || 0, open.loaded);
  const note = open.edges >= EDGE_CAP ? " · capped by the server (" + atlasNum(EDGE_CAP) + " max)"
    : open.loaded < total ? " · among the loaded drawers" : " · all";
  return [["loaded", atlasNum(open.loaded) + " of " + atlasNum(total) + " drawers"],
    ["edges shown", atlasNum(open.edges) + note]];
}

function describeDrawer({ estate, wing, room, drawer, edgeLines }) {
  const shown = atlasDisplayName(drawer, "drawer");
  const facts = drawer.factCount > 0 ? atlasNum(drawer.factCount) + " · " + word(CONFIDENCE, drawer.confidence) : "0";
  const code = atlasWithheld(drawer.sensitivity) ? "withheld" : atlasTrustedFdcCode(drawer.udcCode) ?? "none";
  const rows = [["id", atlasDrawerIdText(drawer.id, drawer.sensitivity)], ["path", atlasPath(estate, wing, room)],
    ["shelf", drawer.chestGroupId ? "chest group" : "room shelf"], ["trust", word(TRUST, drawer.trust)],
    ["state", word(STATE, drawer.state) + (atlasTombstoned(drawer) ? " · tombstoned" : "")],
    ["sensitivity", shown.tier], ["facts", facts], ["FDC code", code],
    ["created", atlasDate(drawer.createdTs)], ["last active", atlasDate(drawer.lastActiveTs)], ...(edgeLines || [])];
  return { title: shown.text, rows };
}
