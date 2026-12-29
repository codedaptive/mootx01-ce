import { atlasClear } from "./atlasClear.mjs";
import { atlasEl } from "./atlasEl.mjs";
import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasLegendColours } from "./atlasLegendColours.mjs";
import { atlasRecencyColor } from "./atlasRecencyColor.mjs";
import { atlasWake } from "./atlasWake.mjs";

function swatch(cls, colour) {
  const s = atlasEl("span", "atlas-sw " + (cls || ""));
  if (colour) s.style.setProperty("--sw", colour);
  return s;
}

function item(sw, text) {
  const row = atlasEl("span", "atlas-li");
  row.append(sw, atlasEl("span", null, text));
  return row;
}

function section(body, title) {
  const sec = atlasEl("div", "atlas-lsect");
  const items = atlasEl("div", "atlas-litems");
  sec.append(atlasEl("div", "atlas-lhead", title), items);
  body.appendChild(sec);
  return items;
}

// The legend: every row of the encoding, swatches from atlasEncoding. The
// tunnel kind and lifecycle rows are toggle chips that set the arc shader's
// masks, and "contested only" shows only contested tunnels. Collapsed at first
// so the city keeps the stage; its header keeps the recency ramp in view.
export function atlasLegend(a) {
  const host = a.el.legend;
  atlasClear(host);
  const ramp = "linear-gradient(90deg," + [0, 0.25, 0.5, 0.75, 1]
    .map((t) => "rgb(" + atlasRecencyColor(t).map((v) => Math.round(v * 255)).join(",") + ")").join(",") + ")";
  const head = atlasEl("button", "atlas-lgtoggle");
  head.type = "button";
  head.append(atlasEl("span", null, "Legend"), swatch("atlas-sw-ramp", ramp), atlasEl("span", "atlas-lgnote", "old → recent"));
  head.setAttribute("aria-expanded", "false");
  const body = atlasEl("div", "atlas-lbody");
  body.hidden = true;
  const toggle = () => {
    const open = head.getAttribute("aria-expanded") !== "true";
    head.setAttribute("aria-expanded", open ? "true" : "false");
    body.hidden = !open;
    host.classList.toggle("atlas-legend-open", open);
    a.labelsDirty = true;
    atlasWake(a);
  };
  head.addEventListener("click", toggle);
  a.cleanup.push(() => head.removeEventListener("click", toggle));
  host.append(head, body);
  const chip = (name, sw, text, on) => {
    const b = atlasEl("button", "atlas-chip");
    b.type = "button";
    b.dataset.atlasChip = name;
    b.setAttribute("aria-pressed", on ? "true" : "false");
    b.append(sw, atlasEl("span", null, text));
    const click = () => {
      const next = b.getAttribute("aria-pressed") !== "true";
      b.setAttribute("aria-pressed", next ? "true" : "false");
      const [kind, n] = name.split("-");
      const mask = kind === "kind" ? a.u.uKindMask : a.u.uLifeMask;
      if (kind === "contested") a.u.uContestedOnly.value = next ? 1 : 0;
      else mask.value = next ? mask.value | (1 << Number(n)) : mask.value & ~(1 << Number(n));
      a.dirty = true;
      atlasWake(a);
    };
    b.addEventListener("click", click);
    a.cleanup.push(() => b.removeEventListener("click", click));
    return b;
  };
  const blocks = section(body, "Blocks · area = drawers");
  blocks.append(item(swatch("atlas-sw-ramp", ramp), "colour: last active, old → now"),
    item(swatch("atlas-sw-height"), "height: tunnels + facts (log)"),
    item(swatch("atlas-sw-restricted", atlasEncoding.sensitivity.restricted), "withheld · no name"),
    item(swatch("atlas-sw-group", atlasEncoding.sensitivity.restricted), "withheld chest group"));
  a.legendColours = section(body, "Drawers");
  atlasLegendColours(a);
  const glyphs = section(body, "Drawer state");
  for (const [cls, text] of [["disc", "live"], ["ring", "pending"], ["diamond", "contested"], ["cross", "ended"],
    ["ghost", "tombstoned"], ["square", "restricted / secret"], ["fact", "has facts"]]) {
    glyphs.appendChild(item(swatch("atlas-g atlas-g-" + cls), text));
  }
  const kinds = section(body, "Tunnel kind");
  atlasEncoding.tunnelKind.forEach((k, i) => kinds.appendChild(chip("kind-" + i, swatch("atlas-sw-dot", k.color), k.name, true)));
  const lifes = section(body, "Lifecycle · strength");
  atlasEncoding.lifecycle.forEach((l, i) => lifes.appendChild(chip("life-" + i, swatch("atlas-sw-line atlas-sw-" + l.name), l.name, true)));
  for (const s of atlasEncoding.strength) {
    const sw = swatch("atlas-sw-width");
    sw.style.setProperty("--w", s.width + "px");
    lifes.appendChild(item(sw, s.name));
  }
  lifes.appendChild(chip("contested", swatch("atlas-sw-contested", atlasEncoding.contested), "contested only", false));
  const edges = section(body, "Other edges · live");
  edges.append(item(swatch("atlas-sw-line atlas-sw-kg", atlasEncoding.edgeType.kgFact), "fact"),
    item(swatch("atlas-sw-line atlas-sw-kg", atlasEncoding.edgeType.nmf_bond), "lattice"),
    item(swatch("atlas-sw-bridge", atlasEncoding.edgeType.tunnel), "bridge"),
    item(swatch("atlas-sw-ringev", atlasEncoding.event.capture), "captured"));
}
