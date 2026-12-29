// Event rings: an expanding ring on the ground where a drawer was captured.
// iP = (centre, birth s), iC = (rgb, radius).
export const atlasRingShader = Object.freeze({
  vertex: `
  uniform float uTime;
  uniform float uRingLife;
  attribute vec4 iP;
  attribute vec4 iC;
  varying vec2 vP;
  varying vec3 vC;
  varying float vK;
  void main() {
    float age = uTime - iP.w;
    if (age < 0.0 || age > uRingLife) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
    float k = age / uRingLife;
    float r = iC.w * (0.35 + 1.65 * (1.0 - (1.0 - k) * (1.0 - k)));
    vP = position.xz * 2.0;
    vC = iC.rgb;
    vK = k;
    gl_Position = projectionMatrix * viewMatrix * vec4(iP.x + position.x * 2.0 * r, iP.y, iP.z + position.z * 2.0 * r, 1.0);
  }`,
  fragment: `
  varying vec2 vP;
  varying vec3 vC;
  varying float vK;
  void main() {
    float r = length(vP);
    float w = max(fwidth(r), 1e-4) * 1.5;
    float ring = 1.0 - smoothstep(0.0, w + 0.06, abs(r - 0.9));
    float fill = (1.0 - smoothstep(0.0, 0.9, r)) * 0.18;
    float a = (ring + fill) * (1.0 - vK);
    if (a < 0.01) discard;
    gl_FragColor = vec4(vC * a * 1.4, 1.0);
  }`,
});
