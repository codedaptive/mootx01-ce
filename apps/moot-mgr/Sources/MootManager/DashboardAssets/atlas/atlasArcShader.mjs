// Fat arcs: a unit strip of 16 segments (aT along, aSide across). The vertex
// shader evaluates the quadratic Bezier at t and a nearby t, projects both and
// offsets across in screen space, so width is in CSS pixels. iA = (start,
// apex), iB = (end, unused), iC = (rgb, alpha), iS = (width px, dash, gap,
// chord), iM = (kind, lifecycle, contested, unused). Kinds 0-9 and lifecycles
// 0-4 are the atlasEncoding rows and obey the legend's masks; bridges carry
// kind 10 and lifecycle 5, which no mask filters.
export const atlasArcShader = Object.freeze({
  vertex: `
  uniform vec2 uViewport;
  uniform float uPixelRatio;
  attribute float aT;
  attribute float aSide;
  attribute vec4 iA;
  attribute vec4 iB;
  attribute vec4 iC;
  attribute vec4 iS;
  attribute vec4 iM;
  varying float vDist;
  varying float vHalf;
  varying float vHalo;
  varying float vT;
  varying vec4 vC;
  varying vec4 vS;
  varying vec4 vM;
  vec3 bez(float t) {
    vec3 m = (iA.xyz + iB.xyz) * 0.5;
    vec3 c = vec3(m.x, m.y + 2.0 * iA.w, m.z);
    float u = 1.0 - t;
    return u * u * iA.xyz + 2.0 * u * t * c + t * t * iB.xyz;
  }
  void main() {
    float t = aT;
    float t2 = t < 0.99 ? t + 0.01 : t - 0.01;
    mat4 vp = projectionMatrix * viewMatrix;
    vec4 cp = vp * vec4(bez(t), 1.0);
    vec4 cq = vp * vec4(bez(t2), 1.0);
    vec2 sp = cp.xy / cp.w * uViewport * 0.5;
    vec2 sq = cq.xy / cq.w * uViewport * 0.5;
    vec2 dir = (sq - sp) * (t < 0.99 ? 1.0 : -1.0);
    dir = length(dir) > 1e-6 ? normalize(dir) : vec2(1.0, 0.0);
    vec2 nrm = vec2(-dir.y, dir.x);
    float w = iS.x * uPixelRatio;
    float halo = iM.z > 0.5 ? 5.0 * uPixelRatio : 0.0;
    float hw = w * 0.5 + uPixelRatio + halo;
    cp.xy += nrm * aSide * hw / (uViewport * 0.5) * cp.w;
    vDist = aSide * hw;
    vHalf = w * 0.5;
    vHalo = halo;
    vT = t;
    vC = iC;
    vS = iS;
    vM = iM;
    gl_Position = cp;
  }`,
  fragment: `
  uniform float uTime;
  uniform float uPixelRatio;
  uniform int uKindMask;
  uniform int uLifeMask;
  uniform int uContestedOnly;
  uniform vec3 uContested;
  varying float vDist;
  varying float vHalf;
  varying float vHalo;
  varying float vT;
  varying vec4 vC;
  varying vec4 vS;
  varying vec4 vM;
  void main() {
    int kind = int(vM.x + 0.5);
    int life = int(vM.y + 0.5);
    bool contested = vM.z > 0.5;
    if (kind < 10 && ((uKindMask >> kind) & 1) == 0) discard;
    if (life < 5 && ((uLifeMask >> life) & 1) == 0) discard;
    if (uContestedOnly == 1 && !contested) discard;
    float alpha = vC.a;
    if (vS.y > 0.0 && mod(vT * vS.w, vS.y + vS.z) > vS.y) discard;
    float d = abs(vDist);
    float core = clamp(vHalf + 0.5 * uPixelRatio - d, 0.0, 1.0);
    vec3 rgb = vC.rgb * core * alpha;
    if (contested) {
      float pulse = 0.5 + 0.5 * sin(uTime * 5.0);
      float halo = (1.0 - smoothstep(vHalf, vHalf + vHalo, d)) * (1.0 - core) * (0.25 + 0.5 * pulse);
      rgb += uContested * halo + vec3(1.0) * core * 0.25 * pulse;
    }
    if (max(rgb.r, max(rgb.g, rgb.b)) < 0.002) discard;
    gl_FragColor = vec4(rgb, 1.0);
  }`,
});
