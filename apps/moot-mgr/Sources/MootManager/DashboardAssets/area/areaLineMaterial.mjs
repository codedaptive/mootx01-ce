import * as THREE from "three";

// The arc shader for bridges and an open room's edges. aStyle: 0 solid, 1
// marching dashes (proposed), 2 pulse (contested), 3 dotted (withdrawn).
// aEnds holds the arc's two drawer indices, so a selected drawer (uSel, -1 for
// none) lifts its own edges and dims the rest. uTime is the run's shared clock.
export function areaLineMaterial(s) {
  return new THREE.ShaderMaterial({
    uniforms: { uTime: s.u.uTime, uSel: { value: -1 }, uOpacity: { value: 1 } },
    vertexShader: `
      uniform float uSel;
      attribute vec4 aColor; attribute float aDash; attribute float aStyle; attribute vec2 aEnds;
      varying vec4 vColor; varying float vDash; varying float vStyle;
      void main() {
        vColor = aColor; vDash = aDash; vStyle = aStyle;
        if (uSel >= 0.0) {
          bool hit = abs(aEnds.x - uSel) < 0.5 || abs(aEnds.y - uSel) < 0.5;
          vColor.a = hit ? min(1.0, vColor.a * 3.0 + 0.3) : vColor.a * 0.12;
        }
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }`,
    fragmentShader: `
      uniform float uTime; uniform float uOpacity;
      varying vec4 vColor; varying float vDash; varying float vStyle;
      void main() {
        float a = vColor.a * uOpacity;
        if (vStyle > 0.5 && vStyle < 1.5) a *= step(0.45, fract(vDash - uTime * 0.9));
        else if (vStyle > 1.5 && vStyle < 2.5) a *= 0.45 + 0.55 * (0.5 + 0.5 * sin(uTime * 5.0));
        else if (vStyle > 2.5) a *= step(0.55, fract(vDash * 1.5));
        if (a < 0.003) discard;
        gl_FragColor = vec4(vColor.rgb, min(a, 1.0));
      }`,
    transparent: true, depthWrite: false, depthTest: false, blending: THREE.AdditiveBlending,
  });
}
