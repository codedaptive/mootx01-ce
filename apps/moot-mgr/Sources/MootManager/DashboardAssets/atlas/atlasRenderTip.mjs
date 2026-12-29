import { atlasDescribe } from "./atlasDescribe.mjs";
import { atlasFillPanel } from "./atlasFillPanel.mjs";
import { atlasSubject } from "./atlasSubject.mjs";

// The hover tooltip beside the pointer (flipped left near the stage's right
// edge), hidden while nothing is hovered or a button is down.
export function atlasRenderTip(a) {
  const tip = a.el.tip;
  const hit = a.hover;
  if (!hit || !a.pointer || a.down) { tip.hidden = true; return; }
  atlasFillPanel(tip, atlasDescribe(atlasSubject(hit)));
  tip.hidden = false;
  const { x: px, y: py } = a.pointer;
  const w = tip.offsetWidth, h = tip.offsetHeight;
  const x = px + 18 + w > a.width - 8 ? px - 18 - w : px + 18;
  const y = Math.min(Math.max(8, py + 18), a.height - h - 8);
  tip.style.transform = "translate(" + Math.round(Math.max(8, x)) + "px," + Math.round(y) + "px)";
}
