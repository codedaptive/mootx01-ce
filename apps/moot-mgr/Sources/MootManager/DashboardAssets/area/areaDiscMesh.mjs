import * as THREE from "three";

// Flat discs on the estate plane, one instanced quad each: wing floors, an
// open room's plate and its chest-group regions. The rim keeps a constant
// pixel width (fwidth). iStyle.x is withheld (hatched grey); iStyle.y the
// emphasis (selected or open). areaDiscSet fills an instance.
export function areaDiscMesh(capacity) {
  const n = Math.max(1, capacity);
  const base = new THREE.PlaneGeometry(2, 2);
  const geo = new THREE.InstancedBufferGeometry();
  geo.index = base.index;
  geo.setAttribute("position", base.getAttribute("position"));
  geo.setAttribute("iCenter", new THREE.InstancedBufferAttribute(new Float32Array(n * 3), 3));
  geo.setAttribute("iRadius", new THREE.InstancedBufferAttribute(new Float32Array(n), 1));
  geo.setAttribute("iColor", new THREE.InstancedBufferAttribute(new Float32Array(n * 3), 3));
  geo.setAttribute("iStyle", new THREE.InstancedBufferAttribute(new Float32Array(n * 2), 2));
  geo.instanceCount = capacity;
  const mat = new THREE.ShaderMaterial({
    uniforms: { uOpacity: { value: 1 } },
    vertexShader: `
      attribute vec3 iCenter; attribute float iRadius; attribute vec3 iColor; attribute vec2 iStyle;
      varying vec2 vUv; varying vec3 vColor; varying vec2 vStyle;
      void main() {
        vUv = position.xy; vColor = iColor; vStyle = iStyle;
        vec3 p = iCenter + vec3(position.x * iRadius, 0.0, -position.y * iRadius);
        gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.0);
      }`,
    fragmentShader: `
      uniform float uOpacity;
      varying vec2 vUv; varying vec3 vColor; varying vec2 vStyle;
      void main() {
        float d = length(vUv);
        if (d > 1.0) discard;
        float aa = max(fwidth(d), 1e-4);
        float rim = 1.0 - smoothstep(0.0, aa * 1.5, abs(d - (1.0 - aa * 1.5)));
        float fill = 0.03 + 0.07 * (1.0 - d * d);
        float emph = vStyle.y;
        vec3 col = vColor;
        float a = fill * (0.6 + emph) + rim * (0.30 + 0.6 * emph);
        if (vStyle.x > 0.5) {
          float hatch = step(0.55, fract((gl_FragCoord.x - gl_FragCoord.y) / 9.0));
          col = vec3(0.56, 0.59, 0.70);
          a = rim * (0.45 + 0.5 * emph) + hatch * 0.09;
        }
        a *= uOpacity;
        if (a < 0.003) discard;
        gl_FragColor = vec4(col, a);
      }`,
    transparent: true, depthWrite: false, depthTest: false, blending: THREE.AdditiveBlending,
    side: THREE.DoubleSide,
  });
  const mesh = new THREE.Mesh(geo, mat);
  mesh.frustumCulled = false;
  return mesh;
}
