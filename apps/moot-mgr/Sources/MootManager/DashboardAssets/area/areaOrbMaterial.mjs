import * as THREE from "three";

// The glowing-orb points shader: room orbs before a room opens, and the
// drawers of an open room. aStyle.x is the mode (0 plain, 1 withheld, 2
// hollow, 3 contested, 4 pending; areaDrawerStyle), aStyle.y the opacity.
// aSize is a world radius, so an orb's size follows the zoom (from 2 px up to
// uMaxPx). uScale, uMaxPx and uTime are the run's shared uniforms (areaStart,
// areaResize and areaFrame set them once for every material); uOpacity is this
// material's own fade.
export function areaOrbMaterial(s) {
  return new THREE.ShaderMaterial({
    uniforms: { uScale: s.u.uScale, uMaxPx: s.u.uMaxPx, uTime: s.u.uTime, uOpacity: { value: 1 } },
    vertexShader: `
      uniform float uScale; uniform float uMaxPx;
      attribute float aSize; attribute vec3 aColor; attribute vec2 aStyle;
      varying vec3 vColor; varying vec2 vStyle; varying float vBig;
      void main() {
        vec4 mv = modelViewMatrix * vec4(position, 1.0);
        gl_Position = projectionMatrix * mv;
        vColor = aColor; vStyle = aStyle;
        float px = aSize > 0.0 ? max(2.0, aSize * 2.0 * uScale / max(0.001, -mv.z)) : 0.0;
        vBig = smoothstep(18.0, 90.0, px);
        gl_PointSize = min(px, uMaxPx);
      }`,
    fragmentShader: `
      uniform float uTime; uniform float uOpacity;
      varying vec3 vColor; varying vec2 vStyle; varying float vBig;
      void main() {
        vec2 c = gl_PointCoord * 2.0 - 1.0;
        float d = length(c);
        if (d > 1.0) discard;
        float mode = vStyle.x;
        float rim = smoothstep(0.70, 0.84, d) * (1.0 - smoothstep(0.88, 1.0, d));
        float core = exp(-d * d * 3.4);
        vec3 col = vColor;
        // Small orbs glow; large ones (a big room seen close) turn into a crisp
        // rim over a faint fill, so they never hide what lies under them.
        float bigRim = smoothstep(0.93, 0.975, d) * (1.0 - smoothstep(0.985, 1.0, d));
        float a = mix(core * 0.85 + rim * 0.35, 0.05 + core * 0.06 + bigRim * 0.75, vBig);
        if (mode > 0.5 && mode < 1.5) {
          // Withheld: a grey hatched diamond, a shape no other state uses.
          float dd = abs(c.x) + abs(c.y);
          if (dd > 1.0) discard;
          float drim = smoothstep(0.66, 0.80, dd) * (1.0 - smoothstep(0.86, 1.0, dd));
          float hatch = step(0.5, fract((gl_FragCoord.x + gl_FragCoord.y) / 6.0));
          col = vec3(0.62, 0.64, 0.74);
          a = drim * 1.1 + hatch * 0.22 * (1.0 - dd);
        } else if (mode > 1.5 && mode < 2.5) {
          a = rim * 0.95 + core * 0.10;
        } else if (mode > 2.5 && mode < 3.5) {
          float pulse = 0.55 + 0.45 * sin(uTime * 5.0);
          col = mix(col, vec3(1.0, 0.22, 0.36), smoothstep(0.55, 0.8, d));
          a = core * 0.8 + rim * 1.4 * pulse;
        } else if (mode > 3.5) {
          float ang = atan(c.y, c.x);
          a = core * 0.65 + rim * step(0.0, sin(ang * 8.0));
        }
        a *= vStyle.y * uOpacity;
        if (a < 0.004) discard;
        gl_FragColor = vec4(col, min(a, 1.0));
      }`,
    transparent: true, depthWrite: false, depthTest: false, blending: THREE.AdditiveBlending,
  });
}
