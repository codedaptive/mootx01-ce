import { atlasEl } from "../atlas/atlasEl.mjs";
import { atlasLabelPlan } from "../atlas/atlasLabelPlan.mjs";
import { areaConfig } from "./areaConfig.mjs";
import { areaLabelInput } from "./areaLabelInput.mjs";

// Per kind: the label's class, an estimated character width (no layout is
// read per label) and its height, in css px.
const STYLE = {
  estate: { cls: "area-label area-label-estate", charW: 9.6, h: 24 },
  wing: { cls: "area-label area-label-wing", charW: 7.4, h: 16 },
  room: { cls: "area-label area-label-room", charW: 6.4, h: 14 },
};

// The map label layer. atlasLabelPlan chooses the labels from areaLabelInput
// (so a withheld wing or room is never a candidate and gets no element), and
// this places each one, skipping a label that would leave the stage or
// overlap one already placed: an estate's name above its disc's far edge, a
// wing's above its centre, a room's above its orb. With labels toggled off,
// only the estates are named. Elements are pooled, at most labelMax.
export function areaLabels(s) {
  const refs = new Map();
  for (const E of s.estates) {
    refs.set("estate" + E.id, E);
    for (const w of E.wings) {
      refs.set("wing" + w.id, w);
      for (const r of w.rooms || []) refs.set("room" + r.id, r);
    }
  }
  const pxOf = (kind, m) => {
    const p = s.project(m.x, kind === "room" ? m.y : 0, m.z);
    return p.w > 0 ? 2 * m.r * s.kCss / p.w : 0;
  };
  const view = areaLabelInput(s.estates, pxOf);
  if (!s.showLabels) view.wings = view.rooms = [];
  const boxes = [];
  let used = 0;
  const fits = (label) => {
    if (used >= areaConfig.labelMax) return false;
    const m = refs.get(label.kind + label.key);
    const p = label.kind === "estate" ? s.project(m.ox, 0, m.oz - m.radius) : s.project(m.x, label.kind === "room" ? m.y : 0, m.z);
    if (p.w <= 0) return false;
    const half = label.kind === "estate" ? 0 : m.r * s.kCss / p.w;
    const lift = label.kind === "estate" ? 14 : label.kind === "wing" ? Math.min(half * 0.55, 60) : Math.min(half, 160) + 6;
    const { cls, charW, h } = STYLE[label.kind];
    const w = label.text.length * charW + 12;
    const x0 = p.x - w / 2, y0 = p.y - lift - h / 2;
    if (x0 < 4 || y0 < 4 || x0 + w > s.W - 4 || y0 + h > s.H - 4) return false;
    if (boxes.some((b) => x0 < b[2] && x0 + w > b[0] && y0 < b[3] && y0 + h > b[1])) return false;
    boxes.push([x0 - 3, y0 - 2, x0 + w + 3, y0 + h + 2]);
    let node = s.labelPool[used++];
    if (!node) { node = atlasEl("div"); s.labelPool.push(node); s.el.labels.appendChild(node); }
    if (node.textContent !== label.text) node.textContent = label.text;
    if (node.className !== cls) node.className = cls;
    node.style.transform = "translate(" + Math.round(x0) + "px," + Math.round(y0) + "px)";
    node.hidden = false;
    return true;
  };
  atlasLabelPlan(view, fits);
  for (let i = used; i < s.labelPool.length; i++) s.labelPool[i].hidden = true;
}
