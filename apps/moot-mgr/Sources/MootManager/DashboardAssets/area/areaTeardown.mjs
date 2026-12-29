import { atlasClear } from "../atlas/atlasClear.mjs";
import { areaClearScene } from "./areaClearScene.mjs";

// Ends a run and leaves nothing running: the frame loop, the feed timer,
// every fetch (the generation's and each room's), every listener it added
// (cleanup holds their removals, the live-event unsubscribe and the resize
// observer included), GPU buffers and programs, and the WebGL context itself.
// The markup it filled is emptied for the next mount.
export function areaTeardown(s) {
  if (!s.alive) return;
  s.alive = false;
  cancelAnimationFrame(s.raf);
  clearTimeout(s.feedTimer);
  if (s.abort) s.abort.abort();
  for (const remove of s.cleanup.splice(0)) remove();
  areaClearScene(s);
  s.controls.dispose();
  s.renderer.dispose();
  s.renderer.forceContextLoss();
  s.renderer.domElement.remove();
  for (const key of ["labels", "tip", "inspector", "crumbs", "legend", "estates", "feed"]) atlasClear(s.el[key]);
  s.labelPool = [];
  s.el.tip.hidden = true;
  s.el.progress.firstElementChild.style.width = "0%";
  s.el.progress.classList.remove("area-progress-done");
}
