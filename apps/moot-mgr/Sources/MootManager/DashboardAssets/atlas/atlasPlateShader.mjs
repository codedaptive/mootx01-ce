// Room plates (aPlate = distances to the plate's four edges, so the rim is a
// world-unit width): a shelf under loaded drawers (mode 0), the not-loaded
// remainder of a region (mode 1, dim with a sparse diagonal hatch so it never
// reads as shelf), and a withheld chest group (mode 2, hatched and desaturated
// with a violet rim).
export const atlasPlateShader = Object.freeze({
  vertex: `
  attribute vec4 aPlate;
  attribute float aMode;
  varying vec4 vPlate;
  varying float vMode;
  varying vec2 vXZ;
  void main() {
    vPlate = aPlate;
    vMode = aMode;
    vXZ = position.xz;
    gl_Position = projectionMatrix * viewMatrix * vec4(position, 1.0);
  }`,
  fragment: `
  uniform vec3 uRestricted;
  varying vec4 vPlate;
  varying float vMode;
  varying vec2 vXZ;
  float band(float edge, float v) { float w = max(fwidth(v), 1e-5); return 1.0 - smoothstep(edge - w, edge + w, v); }
  void main() {
    float e = min(min(vPlate.x, vPlate.y), min(vPlate.z, vPlate.w));
    float size = max(vPlate.x + vPlate.z, vPlate.y + vPlate.w);
    float rimW = clamp(size * 0.004, 0.01, 0.08);
    vec3 col;
    if (vMode < 0.5) {
      col = mix(vec3(0.075, 0.095, 0.16), vec3(0.18, 0.24, 0.36), band(rimW, e));
    } else if (vMode < 1.5) {
      float period = clamp(size / 30.0, 0.12, 1.2);
      float hatch = band(0.05, abs(fract((vXZ.x - vXZ.y) / period) - 0.5));
      col = vec3(0.032, 0.036, 0.058) + hatch * vec3(0.05, 0.055, 0.08);
      col = mix(col, vec3(0.12, 0.13, 0.18), band(rimW, e));
    } else {
      float period = clamp(size / 12.0, 0.05, 0.6);
      float hatch = band(0.11, abs(fract((vXZ.x + vXZ.y) / period) - 0.5));
      col = vec3(0.05, 0.05, 0.065) + hatch * uRestricted * 0.3;
      col = mix(col, uRestricted * 0.8, band(rimW * 1.5, e));
    }
    gl_FragColor = vec4(col, 1.0);
  }`,
});
