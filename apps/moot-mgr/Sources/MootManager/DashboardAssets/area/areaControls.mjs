import { atlasClear } from "../atlas/atlasClear.mjs";
import { atlasDisplayName } from "../atlas/atlasDisplayName.mjs";
import { atlasEl } from "../atlas/atlasEl.mjs";
import { atlasNum } from "../atlas/atlasNum.mjs";
import { areaChain } from "./areaChain.mjs";
import { areaHome } from "./areaHome.mjs";
import { areaInspector } from "./areaInspector.mjs";
import { areaLoadEstates } from "./areaLoadEstates.mjs";
import { areaSelect } from "./areaSelect.mjs";

// The area bar and panel controls of one run; each listener's removal goes on
// s.cleanup. Estate chips: one checkbox per hosted estate (its display name and
// drawer count; the id stays in memory), at least one always checked. The
// facts, lattice, communities and labels toggles; Reset view; the breadcrumb's
// level buttons and the inspector's room list. A user's choice drops a place
// still waiting to arrive.
export function areaControls(s) {
  const el = s.el;
  const on = (target, type, handler) => {
    target.addEventListener(type, handler);
    s.cleanup.push(() => target.removeEventListener(type, handler));
  };
  atlasClear(el.estates);
  const boxes = s.rows.map((row) => {
    const label = atlasEl("label", "area-estate");
    const box = atlasEl("input");
    box.type = "checkbox";
    box.checked = s.shown.includes(row.id);
    label.append(box, atlasEl("span", "area-estate-name", atlasDisplayName(row, "estate").text),
      atlasEl("b", null, atlasNum(row.drawerCount)));
    el.estates.appendChild(label);
    return box;
  });
  for (const box of boxes) {
    on(box, "change", () => {
      const ids = s.rows.filter((row, k) => boxes[k].checked).map((row) => row.id);
      if (!ids.length) { box.checked = true; return; }
      s.shown = ids;
      s.pending = null;
      areaLoadEstates(s);
    });
  }
  const toggle = (button, key, after) => on(button, "click", () => {
    s[key] = !s[key];
    button.setAttribute("aria-pressed", s[key] ? "true" : "false");
    after();
  });
  toggle(el.kg, "showKg", () => {
    for (const layer of s.layers.values()) layer.kg.visible = s.showKg;
    areaInspector(s);
  });
  toggle(el.lattice, "showLattice", () => {
    for (const layer of s.layers.values()) layer.lattice.visible = s.showLattice;
    areaInspector(s);
  });
  toggle(el.communities, "showCommunities", () => {
    for (const layer of s.layers.values()) {
      const attr = layer.points.geometry.getAttribute("aColor");
      attr.array.set(s.showCommunities ? layer.commCol : layer.col);
      attr.needsUpdate = true;
    }
  });
  toggle(el.labelsToggle, "showLabels", () => { s.labelsDirty = true; });
  on(el.home, "click", () => { s.pending = null; areaHome(s, false); });
  on(el.crumbs, "click", (e) => {
    const button = e.target.closest("button[data-area-level]");
    if (!button) return;
    s.pending = null;
    const level = button.dataset.areaLevel;
    const c = areaChain(s.sel);
    if (level === "home") areaHome(s, false);
    else if (level === "estate") areaSelect(s, { kind: "estate", estate: c.estate }, true);
    else if (level === "wing") areaSelect(s, { kind: "wing", wing: c.wing }, true);
    else if (level === "room") areaSelect(s, { kind: "room", room: c.room, wing: c.wing }, true);
  });
  on(el.inspector, "click", (e) => {
    const button = e.target.closest("button[data-area-pick]");
    if (!button || !s.sel || s.sel.kind !== "wing") return;
    const room = s.sel.wing.largest[Number(button.dataset.areaPick)];
    s.pending = null;
    if (room) areaSelect(s, { kind: "room", room, wing: room.wing }, true);
  });
}
