import { atlasConfig } from "./atlasConfig.mjs";
import { atlasEl } from "./atlasEl.mjs";
import { atlasLabelPlan } from "./atlasLabelPlan.mjs";
import { atlasPick } from "./atlasPick.mjs";
import { atlasProject } from "./atlasProject.mjs";
import { atlasScreenCorner } from "./atlasScreenCorner.mjs";
import { atlasScreenWidth } from "./atlasScreenWidth.mjs";

const STYLE = {
  estate: { cls: "atlas-label atlas-label-estate", charW: 8.4, h: 22 },
  wing: { cls: "atlas-label atlas-label-wing", charW: 7.1, h: 16 },
  room: { cls: "atlas-label atlas-label-room", charW: 6.3, h: 14 },
};

// The map label layer: atlasLabelPlan chooses the labels, and this places each
// one, skipping a label that would overlap a placed one, a panel or the stage
// edge, or whose anchor is hidden behind another block (the pick there must
// land on the labelled wing or room). Estates are named below their island's
// near edge, districts just inside their top-left corner on screen, blocks on
// their centre. Text width is estimated from the character count so no layout
// is read per label; elements are reused.
export function atlasLabels(a) {
  const placed = [];
  const stage = a.el.stage.getBoundingClientRect();
  for (const node of [a.el.crumbs, a.el.inspector, a.el.legend, a.el.feed, a.el.status]) {
    if (node.hidden || !node.firstChild) continue;
    const r = node.getBoundingClientRect();
    if (r.width && r.height) placed.push([r.left - stage.left - 4, r.top - stage.top - 4, r.right - stage.left + 4, r.bottom - stage.top + 4]);
  }
  const p = a.proj, refs = new Map(), view = { estates: [], wings: [], rooms: [] };
  for (const I of a.islands.values()) {
    refs.set("estate" + I.id, I);
    view.estates.push({ key: I.id, item: I.info });
    for (const W of I.wings) {
      const loaded = W.state === "loaded";
      const px = atlasScreenWidth(a, W.rect, loaded ? atlasConfig.plotH : W.height);
      refs.set("wing" + W.id, W);
      view.wings.push({ key: W.id, item: W.data, px, loaded });
      if (!loaded || px < 300) continue;
      let misses = 0;
      for (const R of W.sortedRooms) {
        if (misses >= 300) break;
        const rpx = atlasScreenWidth(a, R.rect, atlasConfig.plotH + (R.open ? atlasConfig.floorH : R.height));
        misses = rpx < 60 ? misses + 1 : 0;
        refs.set("room" + R.id, R);
        view.rooms.push({ key: R.id, item: R.data, px: rpx, wingKey: W.id });
      }
    }
  }
  let used = 0;
  // (x, y) is the label's top-left corner when `corner`, else the point it is centred above.
  const put = (label, x, y, corner) => {
    const { cls, charW, h } = STYLE[label.kind];
    const w = label.text.length * charW + 12;
    const x0 = corner ? x : x - w / 2, y0 = corner ? y : y - h - 4;
    if (x0 < 4 || y0 < 4 || x0 + w > a.width - 4 || y0 + h > a.height - 4) return false;
    for (const b of placed) if (x0 < b[2] && x0 + w > b[0] && y0 < b[3] && y0 + h > b[1]) return false;
    placed.push([x0 - 3, y0 - 2, x0 + w + 3, y0 + h + 2]);
    let node = a.labelPool[used++];
    if (!node) { node = atlasEl("div"); a.labelPool.push(node); a.el.labels.appendChild(node); }
    if (node.textContent !== label.text) node.textContent = label.text;
    if (node.className !== cls) node.className = cls;
    node.style.transform = "translate(" + Math.round(x0) + "px," + Math.round(y0) + "px)";
    node.hidden = false;
    return true;
  };
  atlasLabelPlan(view, (label) => {
    const ref = refs.get(label.kind + label.key);
    if (label.kind === "estate") {
      atlasProject(a, ref.rect.x + ref.rect.w / 2, 0, ref.rect.z + ref.rect.d + 1.5, p);
      return p[2] === 1 && put(label, p[0], p[1] + 30, false);
    }
    if (label.kind === "wing") {
      const c = atlasScreenCorner(a, ref.rect, ref.state === "loaded" ? atlasConfig.plotH : ref.height);
      const hit = c && atlasPick(a, c[0] + 10, c[1] + 10);
      return !!hit && hit.W === ref && put(label, c[0] + 4, c[1] + 3, true);
    }
    const top = atlasConfig.plotH + (ref.open ? atlasConfig.floorH : ref.height);
    atlasProject(a, ref.rect.x + ref.rect.w / 2, top, ref.rect.z + ref.rect.d / 2, p);
    if (!p[2]) return false;
    const [x, y] = p;
    const hit = atlasPick(a, x, y);
    // y + 11 centres the 14 px label on the block's centre (put centres it 4 px above the point).
    return !!hit && hit.R === ref && put(label, x, y + 11, false);
  });
  for (let i = used; i < a.labelPool.length; i++) a.labelPool[i].hidden = true;
}
