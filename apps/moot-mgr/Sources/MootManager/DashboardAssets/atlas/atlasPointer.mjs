import { atlasConfig } from "./atlasConfig.mjs";
import { atlasFlyToRect } from "./atlasFlyToRect.mjs";
import { atlasFocusWing } from "./atlasFocusWing.mjs";
import { atlasOpenAndFly } from "./atlasOpenAndFly.mjs";
import { atlasPick } from "./atlasPick.mjs";
import { atlasRenderTip } from "./atlasRenderTip.mjs";
import { atlasResize } from "./atlasResize.mjs";
import { atlasSelect } from "./atlasSelect.mjs";
import { atlasUp } from "./atlasUp.mjs";
import { atlasWake } from "./atlasWake.mjs";

// The run's pointer, key, camera and resize listeners; each removal goes on
// a.cleanup. Hover is a.pointer in stage px. A click selects; a click that
// ends a drag of more than 5 px selects nothing. Double-click flies to a wing
// and focuses it, opens a room and flies to it, or frames an island. Esc goes
// one level up unless a form field has the focus.
export function atlasPointer(a) {
  const canvas = a.renderer.domElement;
  const local = (e) => {
    const r = canvas.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  };
  const on = (target, type, handler) => {
    target.addEventListener(type, handler);
    a.cleanup.push(() => target.removeEventListener(type, handler));
  };
  on(canvas, "pointermove", (e) => { a.pointer = local(e); a.pointerDirty = true; atlasWake(a); });
  on(canvas, "pointerleave", () => { a.pointer = null; a.pointerDirty = true; atlasWake(a); });
  on(canvas, "pointerdown", (e) => { a.down = { x: e.clientX, y: e.clientY }; a.dragged = false; atlasRenderTip(a); });
  on(canvas, "pointerup", (e) => {
    if (a.down && Math.hypot(e.clientX - a.down.x, e.clientY - a.down.y) > atlasConfig.dragPx) a.dragged = true;
    a.down = null;
  });
  on(canvas, "click", (e) => {
    const p = local(e);
    if (!a.dragged) atlasSelect(a, atlasPick(a, p.x, p.y));
  });
  on(canvas, "dblclick", (e) => {
    const p = local(e);
    const hit = atlasPick(a, p.x, p.y);
    if (!hit) return;
    if (hit.kind === "wing") { atlasSelect(a, hit); atlasFocusWing(a, hit.W); }
    else if (hit.kind === "room") { atlasSelect(a, hit); atlasOpenAndFly(a, hit.R); }
    else if (hit.kind === "estate") atlasFlyToRect(a, hit.I.rect, 4, atlasConfig.polar, null);
  });
  on(document, "keydown", (e) => {
    const tag = e.target && e.target.tagName;
    if (e.key !== "Escape" || tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") return;
    atlasUp(a);
  });
  on(a.controls, "change", () => { a.camMoved = true; atlasWake(a); });
  const observer = new ResizeObserver(() => { if (a.alive) atlasResize(a); });
  observer.observe(a.el.stage);
  a.cleanup.push(() => observer.disconnect());
}
