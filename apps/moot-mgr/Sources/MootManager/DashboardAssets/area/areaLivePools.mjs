import * as THREE from "three";
import { areaConfig } from "./areaConfig.mjs";

// The live layer's ripple pool: areaConfig.ripples expanding rings reused
// round-robin (areaRipple writes one). A ring lives areaConfig.rippleS seconds
// on the run's shared clock: it grows from a quarter of its radius, flashes at
// birth and fades; an unborn or finished slot draws nothing.
export function areaLivePools(s) {
  const n = areaConfig.ripples;
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(n * 3), 3));
  geo.setAttribute("aBorn", new THREE.BufferAttribute(new Float32Array(n).fill(-1e6), 1));
  geo.setAttribute("aRadius", new THREE.BufferAttribute(new Float32Array(n), 1));
  geo.setAttribute("aColor", new THREE.BufferAttribute(new Float32Array(n * 3), 3));
  const mat = new THREE.ShaderMaterial({
    uniforms: { uTime: s.u.uTime, uScale: s.u.uScale, uMaxPx: s.u.uMaxPx, uLife: { value: areaConfig.rippleS } },
    vertexShader: `
      uniform float uTime; uniform float uScale; uniform float uMaxPx; uniform float uLife;
      attribute float aBorn; attribute float aRadius; attribute vec3 aColor;
      varying vec3 vColor; varying float vAge;
      void main() {
        vec4 mv = modelViewMatrix * vec4(position, 1.0);
        gl_Position = projectionMatrix * mv;
        vAge = (uTime - aBorn) / uLife;
        vColor = aColor;
        float r = aRadius * (0.25 + 0.75 * clamp(vAge, 0.0, 1.0));
        float px = max(10.0 + 50.0 * clamp(vAge, 0.0, 1.0), r * 2.0 * uScale / max(0.001, -mv.z));
        gl_PointSize = (vAge < 0.0 || vAge > 1.0) ? 0.0 : min(px, uMaxPx);
      }`,
    fragmentShader: `
      varying vec3 vColor; varying float vAge;
      void main() {
        if (vAge < 0.0 || vAge > 1.0) discard;
        float d = length(gl_PointCoord * 2.0 - 1.0);
        if (d > 1.0) discard;
        float ring = smoothstep(0.78, 0.9, d) * (1.0 - smoothstep(0.92, 1.0, d));
        float flash = exp(-d * d * 6.0) * max(0.0, 1.0 - vAge * 4.0);
        gl_FragColor = vec4(vColor, (ring * 0.9 + flash) * (1.0 - vAge));
      }`,
    transparent: true, depthWrite: false, depthTest: false, blending: THREE.AdditiveBlending,
  });
  s.ripples = new THREE.Points(geo, mat);
  s.ripples.frustumCulled = false;
  s.ripples.renderOrder = 6;
  s.scene.add(s.ripples);
}
