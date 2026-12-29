import { areaArc } from "./areaArc.mjs";
import { areaArcBuffer } from "./areaArcBuffer.mjs";
import { areaArcMesh } from "./areaArcMesh.mjs";
import { areaTunnelStyle } from "./areaTunnelStyle.mjs";

// Segments per arc: tunnels curve high and smooth, bonds stay low and cheap.
const TUNNEL_SEGS = 12;
const BOND_SEGS = 4;

// An open room's edges among its loaded drawers as three arc meshes, so fact
// bonds and lattice toggle without a rebuild: tunnels as tall arcs styled by
// areaTunnelStyle (kind colour, strength, lifecycle; contested pulses red),
// fact bonds low and faint, lattice (nmf_bond) as a lower ghost layer.
// Additive arcs saturate where they pile up, so each family is thinned by its
// count (a room of 8,000 fact bonds reads as haze, not a white disc); a
// contested tunnel keeps its full alpha. Counts each drawer's tunnel and fact
// degree into layer.tunnelDeg and layer.kgDeg. Returns { tunnels, kg,
// lattice, edgeCount }.
export function areaRoomEdges(s, layer, edges, spacing) {
  const drawn = [];
  const count = { tunnel: 0, kgFact: 0, lattice: 0 };
  for (const e of edges) {
    const si = layer.idIndex.get(e.source), ti = layer.idIndex.get(e.target);
    if (si === undefined || ti === undefined) continue;
    const st = areaTunnelStyle(e);
    if (!st.family) continue;
    drawn.push([si, ti, st]);
    count[st.family]++;
  }
  const buf = { tunnel: areaArcBuffer(Math.max(1, count.tunnel * TUNNEL_SEGS)),
    kgFact: areaArcBuffer(Math.max(1, count.kgFact * BOND_SEGS)), lattice: areaArcBuffer(Math.max(1, count.lattice * BOND_SEGS)) };
  const tunnelThin = Math.min(1, 14 / Math.sqrt(count.tunnel + 1));
  const kgAlpha = Math.min(0.08, 1.6 / Math.sqrt(count.kgFact + 1));
  const latticeAlpha = Math.min(0.08, 1.2 / Math.sqrt(count.lattice + 1));
  const dash = Math.max(0.4, spacing * 1.2);
  const P = layer.pos;
  for (const [si, ti, st] of drawn) {
    const a = [P[si * 3], P[si * 3 + 1], P[si * 3 + 2]], b = [P[ti * 3], P[ti * 3 + 1], P[ti * 3 + 2]];
    const d = Math.hypot(b[0] - a[0], b[2] - a[2]);
    if (st.family === "tunnel") {
      const alpha = st.style === 2 ? st.alpha : st.alpha * tunnelThin;
      areaArc(buf.tunnel, a, b, d * 0.28 + spacing, TUNNEL_SEGS, st.rgb, alpha, st.style, [si, ti], dash);
      layer.tunnelDeg[si]++;
      layer.tunnelDeg[ti]++;
    } else if (st.family === "kgFact") {
      areaArc(buf.kgFact, a, b, d * 0.12 + spacing * 0.3, BOND_SEGS, st.rgb, kgAlpha * st.alpha, 0, [si, ti], 0);
      layer.kgDeg[si]++;
      layer.kgDeg[ti]++;
    } else {
      areaArc(buf.lattice, a, b, d * 0.06, BOND_SEGS, st.rgb, latticeAlpha * st.alpha, 0, [si, ti], 0);
    }
  }
  const tunnels = areaArcMesh(s, buf.tunnel), kg = areaArcMesh(s, buf.kgFact), lattice = areaArcMesh(s, buf.lattice);
  tunnels.renderOrder = 4;
  kg.renderOrder = lattice.renderOrder = 3;
  kg.visible = s.showKg;
  lattice.visible = s.showLattice;
  return { tunnels, kg, lattice, edgeCount: drawn.length };
}
