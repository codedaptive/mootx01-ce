import { atlasClear } from "./atlasClear.mjs";
import { atlasDescribe } from "./atlasDescribe.mjs";
import { atlasEl } from "./atlasEl.mjs";
import { atlasFillPanel } from "./atlasFillPanel.mjs";
import { atlasSubject } from "./atlasSubject.mjs";
import { atlasWake } from "./atlasWake.mjs";

function action(name, text) {
  const b = atlasEl("button", "btn atlas-btn", text);
  b.type = "button";
  b.dataset.atlasAction = name;
  return b;
}

// The pinned inspector: the selection's description with its action (fly to
// a district, open or close a room), or, with nothing selected, each selected
// estate's totals and a usage hint.
export function atlasRenderInspector(a) {
  const node = a.el.inspector;
  a.labelsDirty = true;
  atlasWake(a);
  if (!a.sel) {
    atlasClear(node);
    node.appendChild(atlasEl("div", "atlas-ptitle", a.islands.size > 1 ? "Selected estates" : "Estate"));
    for (const I of a.islands.values()) {
      const block = atlasEl("div", "atlas-estate-block");
      atlasFillPanel(block, atlasDescribe({ kind: "estate", estate: I.info }));
      block.firstChild.className = "atlas-sub";
      node.appendChild(block);
    }
    node.appendChild(atlasEl("div", "atlas-hint", "Click a block to inspect · double-click to fly in or open · Esc goes up"));
    return;
  }
  let actions = null;
  if (a.sel.kind === "wing") actions = action("focus", "Fly to district");
  else if (a.sel.kind === "room") actions = a.sel.R.open ? action("close", "Close room") : action("open", "Open room");
  const extra = actions ? atlasEl("div", "atlas-actions") : null;
  if (extra) extra.appendChild(actions);
  atlasFillPanel(node, atlasDescribe(atlasSubject(a.sel)), extra);
}
