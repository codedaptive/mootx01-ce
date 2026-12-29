// Drawers: one point per loaded drawer on its shelf. aGlyph = (glyph, fact
// ring alpha, size factor, brightness); aCell = the shelf cell size in world
// units, so a point scales with the camera like the shelf. Glyphs: 0 disc
// (live), 1 ring (pending), 2 diamond with a red halo (contested), 3 small dim
// cross (ended), 4 faint ghost ring (tombstoned), 5 / 6 dark square with a
// violet / magenta rim (restricted / secret). The fact ring sits outside the
// glyph, its alpha the confidence band. Each shape is a signed distance, and a
// thin dark knockout just outside it keeps glyphs readable where arcs cross.
export const atlasPointsShader = Object.freeze({
  vertex: `
  uniform float uScale;
  uniform float uPixelRatio;
  attribute vec3 aColor;
  attribute vec4 aGlyph;
  attribute float aCell;
  varying vec3 vColor;
  varying vec4 vGlyph;
  varying float vPx;
  void main() {
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    float cellPx = aCell * uScale / max(-mv.z, 0.001);
    // A sprite is at most 0.85 of its shelf cell, so neighbours never overlap; centrality (aGlyph.z, 1 to 2.6)
    // scales it within that, from 0.6 of the limit up to the limit. 3 px is the floor where a glyph still reads.
    float k = clamp((aGlyph.z - 1.0) / 1.1, 0.0, 1.0);
    float px = max(3.0 * uPixelRatio, min(cellPx * 0.85 * mix(0.6, 1.0, k), 36.0 * uPixelRatio));
    gl_PointSize = px;
    vPx = px;
    vColor = aColor;
    vGlyph = aGlyph;
    // A sprite has one depth; pulled towards the camera by its own radius (at most 0.425 of a cell), its lower
    // half is not cut by the floor plate that lies nearer the camera under it.
    mv.z += aCell * 0.45;
    gl_Position = projectionMatrix * mv;
  }`,
  fragment: `
  uniform vec3 uRing;
  uniform vec3 uContested;
  uniform vec3 uRestricted;
  uniform vec3 uSecret;
  varying vec3 vColor;
  varying vec4 vGlyph;
  varying float vPx;
  float fill(float d, float aa) { return 1.0 - smoothstep(-aa, aa, d); }
  void main() {
    vec2 p = gl_PointCoord * 2.0 - 1.0;
    float aa = 1.6 / max(vPx, 1.0);
    float r = length(p);
    int g = int(vGlyph.x + 0.5);
    vec3 col = vColor * vGlyph.w;
    float d;
    float strength = 1.0;
    if (g == 0) {
      d = r - 0.56;
      col += (1.0 - smoothstep(0.0, 0.42, r)) * 0.2;
    } else if (g == 1) {
      d = abs(r - 0.44) - 0.11;
    } else if (g == 2) {
      d = (abs(p.x) + abs(p.y)) * 0.7071 - 0.4;
    } else if (g == 3) {
      vec2 q = vec2(p.x + p.y, p.x - p.y) * 0.7071;
      d = max(min(abs(q.x), abs(q.y)) - 0.08, max(abs(q.x), abs(q.y)) - 0.44);
      col *= 0.6;
      strength = 0.8;
    } else if (g == 4) {
      d = abs(r - 0.42) - 0.05;
      col = vec3(0.55, 0.58, 0.66);
      strength = 0.45;
    } else {
      float sq = max(abs(p.x), abs(p.y));
      d = sq - 0.56;
      col = mix(vec3(0.025, 0.025, 0.04), g == 5 ? uRestricted : uSecret, fill(abs(sq - 0.49) - 0.075, aa));
    }
    float a = fill(d, aa) * strength;
    float knock = fill(d - 0.12, aa) * (1.0 - a) * 0.85;
    if (g == 2) {
      float halo = fill(abs(d - 0.14) - 0.05, aa) * (1.0 - a);
      col = (col * a + uContested * 1.15 * halo) / max(a + halo, 1e-4);
      a = a + halo;
    }
    if (vGlyph.y > 0.0) {
      float ring = fill(abs(r - 0.88) - 0.07, aa) * vGlyph.y * (1.0 - a);
      col = (col * a + uRing * ring) / max(a + ring, 1e-4);
      a = a + ring;
    }
    vec4 c = vec4(col, a);
    c.a = a + knock * (1.0 - a);
    c.rgb = col * a / max(c.a, 1e-4);
    if (c.a < 0.02) discard;
    gl_FragColor = c;
  }`,
});
