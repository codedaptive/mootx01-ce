import { atlasNum } from "../atlas/atlasNum.mjs";

// The progress bar (wings whose rooms have settled) and the status line: the
// run's message when there is one (loading or a failure), else the counts
// drawn so far. Counts only: the line never names an estate, wing or room.
export function areaStatus(s) {
  const bar = s.el.progress;
  const done = s.wingsTotal > 0 && s.wingsSettled >= s.wingsTotal;
  bar.firstElementChild.style.width = (s.wingsTotal ? 100 * s.wingsSettled / s.wingsTotal : 0).toFixed(1) + "%";
  bar.classList.toggle("area-progress-done", done);
  let text = s.message;
  if (!text && s.estates.length) {
    let drawers = 0;
    for (const layer of s.layers.values()) drawers += layer.n;
    const parts = [s.estates.length + (s.estates.length === 1 ? " estate" : " estates"),
      atlasNum(s.wingList.length) + " wings",
      atlasNum(s.roomsFilled) + (s.roomsFilled < s.roomCap ? " of " + atlasNum(s.roomCap) : "") + " rooms"];
    if (s.layers.size) parts.push(atlasNum(drawers) + " drawers in " + s.layers.size + " open rooms");
    text = parts.join(" · ");
  }
  s.el.status.textContent = text;
  s.el.status.hidden = !text;
}
