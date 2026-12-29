import * as THREE from "three";
import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasHex } from "./atlasHex.mjs";
import { atlasInstanced } from "./atlasInstanced.mjs";

const RGB = atlasHex(atlasEncoding.event.capture);

// A pool of capture rings (atlasRingShader): at most `size` alive, the oldest
// reused first, each `life` seconds long.
export class AtlasRings {
  constructor(a, size, life) {
    this.size = size;
    this.life = life;
    this.next = 0;
    this.until = 0;
    this.P = new Float32Array(size * 4);
    this.C = new Float32Array(size * 4);
    for (let i = 0; i < size; i++) this.P[i * 4 + 3] = -1e9;
    this.attrs = { iP: new THREE.InstancedBufferAttribute(this.P, 4).setUsage(THREE.DynamicDrawUsage),
      iC: new THREE.InstancedBufferAttribute(this.C, 4).setUsage(THREE.DynamicDrawUsage) };
    const g = atlasInstanced(a.unitQuad, this.attrs);
    g.instanceCount = size;
    this.mesh = new THREE.Mesh(g, a.mat.ring);
    this.mesh.frustumCulled = false;
    this.mesh.renderOrder = 10;
    a.scene.add(this.mesh);
  }

  // A ring at place { x, y, z, r } born at time t.
  add(place, t) {
    const i = this.next++ % this.size;
    this.P.set([place.x, place.y + 0.03, place.z, t], i * 4);
    this.C.set([RGB[0], RGB[1], RGB[2], place.r], i * 4);
    this.attrs.iP.needsUpdate = this.attrs.iC.needsUpdate = true;
    this.until = t + this.life;
  }
}
