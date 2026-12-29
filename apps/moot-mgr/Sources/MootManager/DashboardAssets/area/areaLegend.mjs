import { atlasClear } from "../atlas/atlasClear.mjs";
import { atlasEl } from "../atlas/atlasEl.mjs";
import { areaCss } from "./areaCss.mjs";
import { areaPalette } from "./areaPalette.mjs";

function section(body, title) {
  const sec = atlasEl("div", "area-lsect");
  sec.appendChild(atlasEl("div", "area-lhead", title));
  body.appendChild(sec);
  return sec;
}

// A legend row: a swatch (a dot, or a line with cls "area-lline") and its text.
function row(host, swatchCls, css, text) {
  const r = atlasEl("span", "area-lrow");
  const sw = atlasEl("i", swatchCls);
  if (css) sw.style.setProperty("--sw", css);
  r.append(sw, text);
  host.appendChild(r);
}

// The legend, collapsed at first so the map keeps the stage; the heat, trust,
// kind and edge-family colours come from areaPalette, the table the renderer
// draws with. Its header
// button's listener goes on s.cleanup.
export function areaLegend(s) {
  const host = s.el.legend;
  atlasClear(host);
  const ramp = "linear-gradient(90deg," + areaPalette.heat.map(([u, rgb]) => areaCss(rgb) + " " + u * 100 + "%").join(",") + ")";
  const head = atlasEl("button", "area-lgtoggle");
  head.type = "button";
  head.setAttribute("aria-expanded", "false");
  const rampSw = atlasEl("i", "area-heat area-heat-head");
  rampSw.style.background = ramp;
  head.append(atlasEl("span", null, "Legend"), rampSw);
  const body = atlasEl("div", "area-lbody");
  body.hidden = true;
  const toggle = () => {
    const open = head.getAttribute("aria-expanded") !== "true";
    head.setAttribute("aria-expanded", open ? "true" : "false");
    body.hidden = !open;
    s.labelsDirty = true;
  };
  head.addEventListener("click", toggle);
  s.cleanup.push(() => head.removeEventListener("click", toggle));
  host.append(head, body);
  const size = section(body, "Size");
  size.appendChild(atlasEl("p", "area-note", "Area is drawers, at every level. A room floats higher and warmer the more recently it was active."));
  const heat = section(body, "Recency (wings, rooms)");
  const bar = atlasEl("div", "area-heat");
  bar.style.background = ramp;
  heat.append(bar, atlasEl("div", "area-heat-keys", "200 days+ · weeks · days · now"));
  const trust = section(body, "Drawer colour: trust");
  for (const [word, rgb] of Object.entries(areaPalette.trust)) {
    row(trust, "area-ldot", areaCss(rgb), word + (word === "ambient" ? " (floor)" : ""));
  }
  const state = section(body, "Drawer glyph: state, sensitivity");
  row(state, "area-ldot area-ldot-contested", null, "contested (pulses red)");
  row(state, "area-ldot area-ldot-pending", null, "pending (dashed ring)");
  row(state, "area-ldot area-ldot-hollow", null, "ended (hollow); tombstoned (faint hollow)");
  row(state, "area-ldot area-ldot-withheld", null, "restricted / secret (withheld)");
  const kinds = section(body, "Tunnel colour: kind");
  for (const [word, rgb] of Object.entries(areaPalette.kind)) row(kinds, "area-ldot", areaCss(rgb), word);
  const life = section(body, "Tunnel line: lifecycle");
  row(life, "area-lline", "#e8eaf2", "active (brightness = strength)");
  row(life, "area-lline area-lline-dashed", "#3ab4ff", "proposed (marching)");
  row(life, "area-lline area-lline-dotted", "#8a8ca0", "withdrawn (dotted)");
  row(life, "area-lline", "#4a4c5c", "retired (ghost)");
  row(life, "area-lline", areaCss(areaPalette.red), "contested (pulse)");
  const other = section(body, "Other edges");
  row(other, "area-lline", areaCss(areaPalette.kgFact), "fact bond (low, faint)");
  row(other, "area-lline", areaCss(areaPalette.lattice), "lattice (off by default)");
  row(other, "area-lline", areaCss(areaPalette.tunnel), "bridge: tunnels between wings or rooms");
  const live = section(body, "Live");
  row(live, "area-ldot", "#ff8c00", "drawer captured (ripple)");
  const withheld = section(body, "Withheld");
  withheld.appendChild(atlasEl("p", "area-note", "Hatched grey, no label: a withheld wing, room, chest group or drawer " +
    "is never named. An open room's regions are its chest groups, unnamed; drawers in none share one more region."));
}
