import { atlasClear } from "./atlasClear.mjs";
import { atlasEl } from "./atlasEl.mjs";
import { atlasEncoding } from "./atlasEncoding.mjs";

// The legend's drawer colour rows for the current colour mode.
export function atlasLegendColours(a) {
  const items = a.legendColours;
  if (!items) return;
  atlasClear(items);
  items.parentNode.firstChild.textContent = "Drawers · colour by " + a.colourMode;
  const add = (colour, text) => {
    const sw = atlasEl("span", "atlas-sw atlas-sw-dot");
    sw.style.setProperty("--sw", colour);
    const row = atlasEl("span", "atlas-li");
    row.append(sw, atlasEl("span", null, text));
    items.appendChild(row);
  };
  if (a.colourMode === "state") for (const [k, v] of Object.entries(atlasEncoding.stateHues)) add(v, k);
  else if (a.colourMode === "code") atlasEncoding.codeHues.forEach((c, i) => add(c, i + "xx"));
  else if (a.colourMode === "community") { add("#7fd1c4", "shared community"); add(atlasEncoding.grey, "singleton"); }
  else for (const t of atlasEncoding.trust) add(t.color, t.name);
  add(atlasEncoding.edgeType.kgFact, "fact ring: confidence");
}
