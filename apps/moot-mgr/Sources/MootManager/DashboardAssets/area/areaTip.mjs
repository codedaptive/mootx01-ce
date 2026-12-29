import { areaDescribe } from "./areaDescribe.mjs";
import { areaFillPanel } from "./areaFillPanel.mjs";

// The hover tooltip beside the pointer, kept inside the stage; hidden while
// nothing is hovered or the pointer is off the canvas.
export function areaTip(s) {
  const tip = s.el.tip;
  const hit = s.hover;
  if (!hit || !s.pointer.inside) { tip.hidden = true; return; }
  areaFillPanel(tip, areaDescribe(s, hit));
  tip.hidden = false;
  const x = Math.min(s.pointer.x + 16, s.W - tip.offsetWidth - 8);
  const y = Math.min(s.pointer.y + 16, s.H - tip.offsetHeight - 8);
  tip.style.transform = "translate(" + Math.round(Math.max(8, x)) + "px," + Math.round(Math.max(8, y)) + "px)";
}
