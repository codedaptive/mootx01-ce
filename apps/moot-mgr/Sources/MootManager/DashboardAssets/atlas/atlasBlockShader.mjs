// Blocks: one instanced unit box (y in [0, 1]) for all wing aggregates, one for
// all rooms. Heights ease on the GPU from iAnim (from, to, start s, duration s)
// against uTime, so an ease costs no buffer upload per frame. iBox = (centre x,
// centre z, w, d); iColor = (rgb, recency); iMeta = (redaction class from
// atlasSensClass, style 0 block / 1 plot / 2 open floor, highlight 0 / 1 hover
// / 2 selected, y base). Rim and hatch widths come from the instance size, so
// they hold in world units at every zoom; fwidth only anti-aliases them. Sides
// are darker than tops and darken towards the ground.
export const atlasBlockShader = Object.freeze({
  vertex: `
  uniform float uTime;
  attribute vec4 iBox;
  attribute vec4 iAnim;
  attribute vec4 iColor;
  attribute vec4 iMeta;
  varying vec3 vLocal;
  varying vec3 vSize;
  varying vec3 vN;
  varying vec4 vColor;
  varying vec4 vMeta;
  varying vec2 vXZ;
  varying float vDepth;
  void main() {
    float k = iAnim.w > 0.0 ? clamp((uTime - iAnim.z) / iAnim.w, 0.0, 1.0) : 1.0;
    k = k * k * (3.0 - 2.0 * k);
    float h = max(mix(iAnim.x, iAnim.y, k), 0.002);
    vec3 world = vec3(iBox.x + position.x * iBox.z, iMeta.w + position.y * h, iBox.y + position.z * iBox.w);
    vLocal = position;
    vSize = vec3(iBox.z, h, iBox.w);
    vN = normal;
    vColor = iColor;
    vMeta = iMeta;
    vXZ = world.xz;
    vec4 mv = viewMatrix * vec4(world, 1.0);
    vDepth = -mv.z;
    gl_Position = projectionMatrix * mv;
  }`,
  fragment: `
  uniform vec3 uFogColor;
  uniform vec2 uFog;
  uniform vec3 uElevated;
  uniform vec3 uRestricted;
  uniform vec3 uSecret;
  varying vec3 vLocal;
  varying vec3 vSize;
  varying vec3 vN;
  varying vec4 vColor;
  varying vec4 vMeta;
  varying vec2 vXZ;
  varying float vDepth;
  float band(float edge, float v) { float w = max(fwidth(v), 1e-5); return 1.0 - smoothstep(edge - w, edge + w, v); }
  void main() {
    float sens = vMeta.x;
    float style = vMeta.y;
    float hl = vMeta.z;
    bool top = vN.y > 0.5;
    float minSide = min(vSize.x, vSize.z);
    float e = min((0.5 - abs(vLocal.x)) * vSize.x, (0.5 - abs(vLocal.z)) * vSize.z);
    float rimW = clamp(minSide * 0.08, 0.012, 0.2);
    vec3 c = vColor.rgb;
    vec3 col;
    if (style > 0.5) {
      vec3 dark = style > 1.5 ? vec3(0.035, 0.045, 0.08) : vec3(0.05, 0.062, 0.105);
      // Plot and open-floor rims are at most 2.5 px wide on screen (an open floor's dimmer): close up, a rim in
      // world units would be a bright bar across the shelf.
      float edge = band(min(rimW * 0.9, 2.5 * fwidth(e)), e) * (style > 1.5 ? 0.7 : 0.9);
      col = top ? mix(dark, c * 0.85 + 0.03, edge) : dark * 0.8;
    } else if (top) {
      // Roofs: a small block is lit all over, so its recency hue reads at a glance. A big roof is an ember: its
      // interior is 0.3 of the hue (this shader writes display values, and at 0.4 the cream end of the ramp
      // still reads pale), a little more saturated, warming towards a full-brightness rim (below), so recency
      // reads as a glowing outline rather than a floodlit slab a third of the island wide.
      float big = smoothstep(0.8, 5.0, minSide);
      float roof = mix(0.95, 0.3, big);
      float warm = exp(-max(e - rimW, 0.0) / (rimW * 1.5 + 0.015 * minSide));
      float luma = dot(c, vec3(0.299, 0.587, 0.114));
      vec3 ember = max(mix(vec3(luma), c, 1.0 + 0.6 * big), 0.0);
      col = ember * (roof + (0.75 - roof) * warm * big);
      // A faint 2-unit grid on big roofs, so a district-sized block reads as a built surface.
      vec2 gq = abs(fract(vXZ / 2.0) - 0.5) * 2.0;
      float gw = max(fwidth(vXZ.x), fwidth(vXZ.y)) * 0.5;
      float grid = max(1.0 - smoothstep(0.0, gw * 2.0, 1.0 - gq.x), 1.0 - smoothstep(0.0, gw * 2.0, 1.0 - gq.y));
      col += c * grid * 0.035 * smoothstep(3.0, 8.0, minSide);
    } else {
      col = c;
    }
    float period = clamp(minSide / 7.0, 0.05, 1.4);
    if (sens > 2.5) {
      col = top ? vec3(0.03, 0.022, 0.04) : vec3(0.02, 0.015, 0.028);
      float s1 = abs(fract((vXZ.x + vXZ.y) / period) - 0.5);
      float s2 = abs(fract((vXZ.x - vXZ.y) / period) - 0.5);
      float lines = max(band(0.06, s1), band(0.06, s2));
      if (top) col = mix(col, uSecret * 0.6, lines * 0.55);
    } else if (sens > 1.5) {
      float g = dot(col, vec3(0.299, 0.587, 0.114));
      col = mix(vec3(g), uRestricted * g * 1.4, 0.2) * 0.8;
      float s = abs(fract((vXZ.x + vXZ.y) / period) - 0.5);
      if (top) col = mix(col, uRestricted * 0.75, band(0.11, s) * 0.6);
    }
    if (!top) {
      float facing = 0.5 + 0.5 * dot(normalize(vN), normalize(vec3(-0.45, 0.0, 0.9)));
      vec3 wall = col * mix(0.2, 0.36, facing) * mix(0.55, 1.0, vLocal.y);
      // Lit windows on the walls of normal blocks: a grid in world units, more windows lit the more recent the
      // block. Where a window would be under ~2 px the grid fades to its average so towers never shimmer.
      float u = abs(vN.x) > 0.5 ? vXZ.y : vXZ.x;
      vec2 cell = vec2(u / 0.34, vLocal.y * vSize.y / 0.3);
      vec2 f = fract(cell);
      float hsh = fract(sin(dot(floor(cell) + vec2(vN.x * 7.0, vN.z * 3.0), vec2(12.9898, 78.233))) * 43758.5453);
      float litP = 0.15 + 0.55 * vColor.w;
      float win = step(hsh, litP) * step(0.24, f.x) * step(f.x, 0.76) * step(0.28, f.y) * step(f.y, 0.72);
      float px = max(fwidth(cell.x), fwidth(cell.y));
      win = mix(win * (0.55 + 0.45 * hsh), litP * 0.18, smoothstep(0.2, 0.55, px));
      float allow = sens < 1.5 && style < 0.5 ? step(0.3, vSize.y) : 0.0;
      col = wall + mix(c, vec3(1.0, 0.86, 0.62), 0.3) * win * allow;
    } else {
      float rim = band(rimW, e);
      // A small block, a plot and an open floor keep a dark rim that parts them from their neighbours; a big
      // roof's rim is its hue at full brightness (the glowing outline).
      vec3 rimCol = mix(col * 0.3, c * 1.05 + 0.02, smoothstep(0.8, 3.0, minSide) * step(style, 0.5));
      float rimA = 0.92;
      if (sens > 2.5) { rimCol = uSecret; rimA = 1.0; }
      else if (sens > 1.5) { rimCol = uRestricted; rimA = 1.0; }
      else if (sens > 0.5) { rimCol = uElevated; rim = band(rimW * 0.6, e); rimA = 1.0; }
      col = mix(col, rimCol, rim * rimA);
      if (sens < 0.5 && style < 0.5) col += (band(rimW * 1.7, e) - rim) * 0.07;
    }
    if (hl > 0.5) {
      col = col * 1.3 + 0.04;
      if (top) col = mix(col, vec3(1.0), band(style > 0.5 ? min(rimW * (style > 1.5 ? 0.45 : 1.1), 2.0 * fwidth(e)) : rimW * 1.1, e) * (hl > 1.5 ? 0.95 : 0.65));
    }
    col = mix(col, uFogColor, smoothstep(uFog.x, uFog.y, vDepth));
    gl_FragColor = vec4(col, 1.0);
  }`,
});
