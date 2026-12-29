import * as THREE from "three";
import { atlasInstanced } from "./atlasInstanced.mjs";

const FIELDS = ["box", "anim", "color", "meta"];
const NAMES = { box: "iBox", anim: "iAnim", color: "iColor", meta: "iMeta" };

// One instanced draw of blocks (all wing aggregates, or all rooms) and the
// glow pools under them, in the layout of atlasBlockShader. Capacity grows by
// doubling; only the touched range of instances is uploaded on flush.
export class AtlasBlockLayer {
  constructor(a, capacity, order) {
    this.a = a;
    this.order = order;
    this.cap = 0;
    this.count = 0;
    this.alloc(capacity);
  }

  // A new geometry with copied arrays; the old geometry's buffers are released.
  alloc(cap) {
    for (const f of FIELDS) {
      const next = new Float32Array(cap * 4);
      if (this[f]) next.set(this[f].subarray(0, this.count * 4));
      this[f] = next;
    }
    this.cap = cap;
    this.attrs = {};
    for (const f of FIELDS) {
      this.attrs[NAMES[f]] = new THREE.InstancedBufferAttribute(this[f], 4).setUsage(THREE.DynamicDrawUsage);
    }
    const body = atlasInstanced(this.a.unitBox, this.attrs), glow = atlasInstanced(this.a.unitQuad, this.attrs);
    body.instanceCount = glow.instanceCount = this.count;
    if (this.mesh) {
      this.mesh.geometry.dispose();
      this.glow.geometry.dispose();
      this.mesh.geometry = body;
      this.glow.geometry = glow;
    } else {
      this.mesh = new THREE.Mesh(body, this.a.mat.block);
      this.glow = new THREE.Mesh(glow, this.a.mat.glow);
      this.mesh.frustumCulled = this.glow.frustumCulled = false;
      this.mesh.renderOrder = this.order;
      this.glow.renderOrder = 5;
      this.a.scene.add(this.mesh, this.glow);
    }
    this.lo = Infinity;
    this.hi = -1;
  }

  ensure(n) {
    if (n <= this.cap) return;
    let cap = this.cap;
    while (cap < n) cap *= 2;
    this.alloc(cap);
  }

  touch(i) {
    if (i < this.lo) this.lo = i;
    if (i + 1 > this.hi) this.hi = i + 1;
  }

  write(i, rect, h0, h1, t, dur, rgb, recency, sens, style, yBase) {
    const o = i * 4;
    this.box.set([rect.x + rect.w / 2, rect.z + rect.d / 2, rect.w, rect.d], o);
    this.anim.set([h0, h1, t, dur], o);
    this.color.set([rgb[0], rgb[1], rgb[2], recency], o);
    this.meta.set([sens, style, 0, yBase], o);
    this.touch(i);
  }

  // The eased height of instance i at time t: the block vertex shader's formula, for picking.
  heightAt(i, t) {
    const o = i * 4;
    let k = this.anim[o + 3] > 0 ? Math.min(1, Math.max(0, (t - this.anim[o + 2]) / this.anim[o + 3])) : 1;
    k = k * k * (3 - 2 * k);
    return Math.max(this.anim[o] + (this.anim[o + 1] - this.anim[o]) * k, 0.002);
  }

  // Eases instance i from its current height to h1 over dur seconds from t, with a new style.
  animate(i, h1, style, t, dur) {
    const o = i * 4;
    this.anim.set([this.heightAt(i, t), h1, t, dur], o);
    this.meta[o + 1] = style;
    this.touch(i);
  }

  highlight(i, level) {
    this.meta[i * 4 + 2] = level;
    this.touch(i);
  }

  // Drops instances [start, start + n), moving the rest down.
  remove(start, n) {
    for (const f of FIELDS) this[f].copyWithin(start * 4, (start + n) * 4, this.count * 4);
    this.count -= n;
    this.touch(start);
    this.hi = Math.max(this.hi, this.count);
  }

  flush() {
    this.mesh.geometry.instanceCount = this.glow.geometry.instanceCount = this.count;
    if (this.hi <= this.lo) return;
    for (const at of Object.values(this.attrs)) {
      at.clearUpdateRanges();
      at.addUpdateRange(this.lo * 4, (this.hi - this.lo) * 4);
      at.needsUpdate = true;
    }
    this.lo = Infinity;
    this.hi = -1;
  }
}
