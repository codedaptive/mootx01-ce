import { atlasClear } from "./atlasClear.mjs";

// Ends a run and leaves nothing running: the frame loop, timers, every
// listener it added (cleanup holds their removals, the live-event
// unsubscribe included), fetches, GPU buffers and programs, and the WebGL
// context itself. The markup it filled is emptied for the next mount.
export function atlasTeardown(a) {
  if (!a.alive) return;
  a.alive = false;
  cancelAnimationFrame(a.raf);
  clearTimeout(a.autoTimer);
  for (const I of a.islands.values()) I.abort.abort();
  for (const remove of a.cleanup.splice(0)) remove();
  a.controls.dispose();
  if (a.fly) for (const resolve of a.fly.waiters.splice(0)) resolve();
  for (const resolve of a.afterRender.splice(0)) resolve();
  const geometries = new Set([a.unitBox, a.unitQuad, a.unitStrip]);
  const materials = new Set(Object.values(a.mat));
  a.scene.traverse((o) => {
    if (o.geometry) geometries.add(o.geometry);
    if (o.material) materials.add(o.material);
  });
  for (const g of geometries) g.dispose();
  for (const m of materials) m.dispose();
  a.renderer.dispose();
  a.renderer.forceContextLoss();
  a.renderer.domElement.remove();
  for (const key of ["labels", "tip", "inspector", "crumbs", "legend", "estates"]) atlasClear(a.el[key]);
  for (const node of [...a.el.feed.querySelectorAll(".atlas-fline")]) node.remove();
  a.el.feedHead.hidden = true;
  a.el.tip.hidden = true;
  a.el.coverage.textContent = "—";
}
