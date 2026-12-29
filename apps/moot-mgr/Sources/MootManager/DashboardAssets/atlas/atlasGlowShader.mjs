// Recency glow: a light pool on the ground under each recent block, sharing the
// block layer's instance attributes. Only blocks with recency above 0.5 glow;
// plots, open floors and withheld blocks do not. The pools blend by max, not
// by sum, so adjacent hot blocks never stack to white.
export const atlasGlowShader = Object.freeze({
  vertex: `
  attribute vec4 iBox;
  attribute vec4 iColor;
  attribute vec4 iMeta;
  varying vec2 vP;
  varying vec2 vHalf;
  varying float vSpread;
  varying vec4 vColor;
  void main() {
    float strength = smoothstep(0.5, 1.0, iColor.w) * step(iMeta.y, 0.5) * step(iMeta.x, 1.5);
    if (strength <= 0.0) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
    float spread = 0.15 + 0.2 * min(iBox.z, iBox.w);
    vec2 size = iBox.zw + 2.0 * spread;
    vec3 world = vec3(iBox.x + position.x * size.x, iMeta.w + 0.01, iBox.y + position.z * size.y);
    vP = position.xz * size;
    vHalf = iBox.zw * 0.5;
    vSpread = spread;
    vColor = vec4(iColor.rgb, strength);
    gl_Position = projectionMatrix * viewMatrix * vec4(world, 1.0);
  }`,
  fragment: `
  varying vec2 vP;
  varying vec2 vHalf;
  varying float vSpread;
  varying vec4 vColor;
  void main() {
    vec2 q = max(abs(vP) - vHalf, 0.0);
    float d = length(q) / vSpread;
    float a = exp(-d * d * 3.5) * vColor.a * 0.25;
    if (a < 0.003) discard;
    gl_FragColor = vec4(vColor.rgb * a, 1.0);
  }`,
});
