import { areaHome } from "./areaHome.mjs";
import { areaResize } from "./areaResize.mjs";
import { areaSelect } from "./areaSelect.mjs";
import { areaTip } from "./areaTip.mjs";

// A pointer that moves farther than this between down and up is a drag (the
// camera orbits), not a click.
const CLICK_PX = 5;

// The run's pointer, key, camera and resize listeners; each removal goes on
// s.cleanup. A click selects what is under it (a wing flies to it, a room
// opens and flies, a drawer lifts its edges) or, on empty space, clears the
// selection; a user's click also drops a place still waiting to arrive. Esc
// goes home unless a form field has the focus.
export function areaPointer(s) {
  const canvas = s.renderer.domElement;
  const on = (target, type, handler) => {
    target.addEventListener(type, handler);
    s.cleanup.push(() => target.removeEventListener(type, handler));
  };
  on(canvas, "pointermove", (e) => {
    const r = canvas.getBoundingClientRect();
    Object.assign(s.pointer, { x: e.clientX - r.left, y: e.clientY - r.top, dirty: true, inside: true });
  });
  on(canvas, "pointerleave", () => {
    s.pointer.inside = false;
    s.hover = null;
    areaTip(s);
  });
  on(canvas, "pointerdown", (e) => { s.down = { x: e.clientX, y: e.clientY }; });
  on(canvas, "pointerup", (e) => {
    const d = s.down;
    s.down = null;
    if (!d || Math.hypot(e.clientX - d.x, e.clientY - d.y) > CLICK_PX) return;
    const r = canvas.getBoundingClientRect();
    const hit = s.pick(e.clientX - r.left, e.clientY - r.top);
    s.pending = null;
    areaSelect(s, hit, !!hit);
  });
  on(document, "keydown", (e) => {
    const tag = e.target && e.target.tagName;
    if (e.key !== "Escape" || tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") return;
    s.pending = null;
    areaHome(s, false);
  });
  on(s.controls, "change", () => { s.lodDirty = s.labelsDirty = s.pointer.dirty = true; });
  const observer = new ResizeObserver(() => { if (s.alive) areaResize(s); });
  observer.observe(s.el.stage);
  s.cleanup.push(() => observer.disconnect());
}
