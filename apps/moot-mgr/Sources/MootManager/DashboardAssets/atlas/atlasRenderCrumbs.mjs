import { atlasClear } from "./atlasClear.mjs";
import { atlasDisplayName } from "./atlasDisplayName.mjs";
import { atlasEl } from "./atlasEl.mjs";

// The breadcrumb: estate › wing › room › drawer of the selection (or of the
// focused wing), each segment a display text; every segment but the last is a
// button that goes back to its level.
export function atlasRenderCrumbs(a) {
  const node = a.el.crumbs;
  atlasClear(node);
  const s = a.sel || (a.focused ? { kind: "wing", I: a.focused.island, W: a.focused } : null);
  const I = s ? s.I : a.islands.values().next().value;
  const segs = [];
  if (I) segs.push(["estate", atlasDisplayName(I.info, "estate").text]);
  if (s && s.W) segs.push(["wing", atlasDisplayName(s.W.data, "wing").text]);
  if (s && s.R) segs.push(["room", atlasDisplayName(s.R.data, "room").text]);
  if (s && s.kind === "drawer") segs.push(["drawer", atlasDisplayName(s.R.open.drawers[s.i], "drawer").text]);
  segs.forEach(([level, text], k) => {
    if (k) node.appendChild(atlasEl("span", "atlas-sep", "›"));
    if (k === segs.length - 1) {
      node.appendChild(atlasEl("span", "atlas-crumb atlas-here", text));
      return;
    }
    const b = atlasEl("button", "atlas-crumb", text);
    b.type = "button";
    b.dataset.atlasLevel = level;
    node.appendChild(b);
  });
}
