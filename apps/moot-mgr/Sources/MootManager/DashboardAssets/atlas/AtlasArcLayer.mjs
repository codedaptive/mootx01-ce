import * as THREE from "three";
import { atlasInstanced } from "./atlasInstanced.mjs";

const FIELDS = ["A", "B", "C", "S", "M"];

// One instanced draw of fat arcs (the bridges, or one open room's tunnels), in
// the layout of atlasArcShader. Only the touched range is uploaded on flush.
export class AtlasArcLayer {
  constructor(a, capacity, order) {
    this.a = a;
    this.cap = capacity;
    this.count = 0;
    this.lo = Infinity;
    this.hi = -1;
    this.attrs = {};
    for (const f of FIELDS) {
      this[f] = new Float32Array(capacity * 4);
      this.attrs["i" + f] = new THREE.InstancedBufferAttribute(this[f], 4).setUsage(THREE.DynamicDrawUsage);
    }
    this.mesh = new THREE.Mesh(atlasInstanced(a.unitStrip, this.attrs), a.mat.arc);
    this.mesh.frustumCulled = false;
    this.mesh.renderOrder = order;
    a.scene.add(this.mesh);
  }

  // Additive arcs saturate to white where hundreds overlap, so a group's
  // brightness scales with 1/sqrt(its size); the lifecycle alphas keep their ratios.
  static gain(n) {
    return Math.min(1, Math.max(0.1, 3.5 / Math.sqrt(Math.max(1, n))));
  }

  // Arc i from p to q (each [x, y, z]); style = { rgb, alpha, width, dash, gap,
  // kind, life, contested }. Apex = 0.25 x chord (at least 0.4), capped at
  // apexCap (14 world units unless given).
  write(i, p, q, style, apexCap = 14) {
    const o = i * 4;
    const chord = Math.hypot(q[0] - p[0], q[1] - p[1], q[2] - p[2]);
    this.A.set([p[0], p[1], p[2], Math.min(apexCap, Math.max(0.4, 0.25 * chord))], o);
    this.B.set([q[0], q[1], q[2], 0], o);
    this.C.set([style.rgb[0], style.rgb[1], style.rgb[2], style.alpha], o);
    this.S.set([style.width, style.dash, style.gap, chord], o);
    this.M.set([style.kind, style.life, style.contested, 0], o);
    if (i < this.lo) this.lo = i;
    if (i + 1 > this.hi) this.hi = i + 1;
  }

  flush() {
    this.mesh.geometry.instanceCount = this.count;
    if (this.hi <= this.lo) return;
    for (const at of Object.values(this.attrs)) {
      at.clearUpdateRanges();
      at.addUpdateRange(this.lo * 4, (this.hi - this.lo) * 4);
      at.needsUpdate = true;
    }
    this.lo = Infinity;
    this.hi = -1;
  }

  dispose() {
    this.a.scene.remove(this.mesh);
    this.mesh.geometry.dispose();
  }
}
