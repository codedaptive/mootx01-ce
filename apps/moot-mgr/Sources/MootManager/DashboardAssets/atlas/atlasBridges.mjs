import { AtlasArcLayer } from "./AtlasArcLayer.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasHex } from "./atlasHex.mjs";
import { atlasWake } from "./atlasWake.mjs";

const TUNNEL = atlasHex(atlasEncoding.edgeType.tunnel), FACT = atlasHex(atlasEncoding.edgeType.kgFact);
const centre = (r, y) => [r.x + r.w / 2, y, r.z + r.d / 2];

// Bridge arcs while the bridges toggle is on: every island's wingBridges
// between district centres, plus the focused wing's roomBridges between its
// block centres; at most atlasConfig.bridgeCap arcs, highest edgeCount first.
// Hue is the edge type (tunnel warm, kgFact blue); width 1 + 1.2·log10(edgeCount) px.
export function atlasBridges(a) {
  const list = [];
  if (a.bridges) {
    for (const I of a.islands.values()) {
      for (const b of I.wingBridges) {
        const s = I.wingById.get(b.source), d = I.wingById.get(b.target);
        if (s && d) list.push({ s: s.rect, d: d.rect, y: 0.25, b });
      }
    }
    const W = a.focused;
    if (W && W.state === "loaded") {
      for (const b of W.roomBridges) {
        const s = W.roomById.get(b.source), d = W.roomById.get(b.target);
        if (s && d) list.push({ s: s.rect, d: d.rect, y: atlasConfig.plotH + 0.1, b });
      }
    }
  }
  list.sort((p, q) => q.b.edgeCount - p.b.edgeCount);
  const n = Math.min(list.length, atlasConfig.bridgeCap);
  if (n > a.bridgeArcs.cap) {
    a.bridgeArcs.dispose();
    let cap = a.bridgeArcs.cap;
    while (cap < n) cap *= 2;
    a.bridgeArcs = new AtlasArcLayer(a, cap, 8);
  }
  const B = a.bridgeArcs;
  const alpha = 0.7 * AtlasArcLayer.gain(n);
  for (let i = 0; i < n; i++) {
    const { s, d, y, b } = list[i];
    B.write(i, centre(s, y), centre(d, y), { rgb: b.edgeType === "kgFact" ? FACT : TUNNEL, alpha,
      width: 1 + 1.2 * Math.log10(Math.max(1, b.edgeCount)), dash: 0, gap: 0,
      kind: atlasConfig.noKind, life: atlasConfig.noLife, contested: 0 });
  }
  B.count = n;
  B.lo = 0;
  B.hi = Math.max(n, 1);
  a.dirty = true;
  atlasWake(a);
}
