import { atlasBridges } from "./atlasBridges.mjs";
import { atlasClear } from "./atlasClear.mjs";
import { atlasCrumbTo } from "./atlasCrumbTo.mjs";
import { atlasDisplayName } from "./atlasDisplayName.mjs";
import { atlasEl } from "./atlasEl.mjs";
import { atlasInspectorAction } from "./atlasInspectorAction.mjs";
import { atlasLegendColours } from "./atlasLegendColours.mjs";
import { atlasNum } from "./atlasNum.mjs";
import { atlasRebuild } from "./atlasRebuild.mjs";
import { atlasRepaintAll } from "./atlasRepaintAll.mjs";
import { atlasResetView } from "./atlasResetView.mjs";
import { atlasUp } from "./atlasUp.mjs";
import { atlasWake } from "./atlasWake.mjs";

// The atlas bar and panel controls of one run; each listener's removal goes on
// a.cleanup. Estate chips: one checkbox per estate (display name and drawer
// count), at least one always checked. Colour by, the lattice and bridges
// toggles, the size mode, Up and Reset view; the inspector's action buttons
// and the breadcrumb's level buttons.
export function atlasControls(a) {
  const el = a.el;
  const on = (target, type, handler) => {
    target.addEventListener(type, handler);
    a.cleanup.push(() => target.removeEventListener(type, handler));
  };
  const pressed = (button, value) => button.setAttribute("aria-pressed", value ? "true" : "false");
  atlasClear(el.estates);
  for (const info of a.estates) {
    const label = atlasEl("label", "atlas-estate");
    const box = atlasEl("input");
    box.type = "checkbox";
    box.value = info.id;
    box.checked = a.selected.includes(info.id);
    label.append(box, atlasEl("span", "atlas-estate-name", atlasDisplayName(info, "estate").text),
      atlasEl("b", null, atlasNum(info.drawerCount)));
    on(box, "change", () => {
      const ids = [...el.estates.querySelectorAll("input[type=checkbox]")].filter((b) => b.checked).map((b) => b.value);
      if (!ids.length) { box.checked = true; return; }
      a.selected = a.estates.map((e) => e.id).filter((id) => ids.includes(id));
      atlasRebuild(a);
    });
    el.estates.appendChild(label);
  }
  on(el.colourBy, "change", () => {
    a.colourMode = el.colourBy.value;
    atlasRepaintAll(a);
    atlasLegendColours(a);
  });
  on(el.lattice, "click", () => {
    a.lattice = !a.lattice;
    pressed(el.lattice, a.lattice);
    for (const R of a.openRooms) if (R.open.latMesh) R.open.latMesh.visible = a.lattice;
    a.dirty = true;
    atlasWake(a);
  });
  on(el.bridges, "click", () => {
    a.bridges = !a.bridges;
    pressed(el.bridges, a.bridges);
    atlasBridges(a);
  });
  on(el.sizeMode, "click", () => {
    a.sizeMode = a.sizeMode === "true" ? "balanced" : "true";
    el.sizeMode.textContent = "size: " + a.sizeMode;
    pressed(el.sizeMode, a.sizeMode === "balanced");
    atlasRebuild(a);
  });
  on(el.up, "click", () => atlasUp(a));
  on(el.reset, "click", () => atlasResetView(a));
  on(el.inspector, "click", (e) => {
    const button = e.target.closest("button[data-atlas-action]");
    if (button) atlasInspectorAction(a, button.dataset.atlasAction);
  });
  on(el.crumbs, "click", (e) => {
    const button = e.target.closest("button[data-atlas-level]");
    if (button) atlasCrumbTo(a, button.dataset.atlasLevel);
  });
}
