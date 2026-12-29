// Ground (a wide plane under the islands, uIsland 0) and island slabs (uIsland
// 1, uRect their footprint): slightly lighter than the background, with a faint
// 10-unit survey grid on the islands and a lit edge, fading into fog with distance.
export const atlasGroundShader = Object.freeze({
  vertex: `
  varying vec3 vW;
  varying float vDepth;
  varying vec3 vN;
  void main() {
    vec4 w = modelMatrix * vec4(position, 1.0);
    vW = w.xyz;
    vN = normal;
    vec4 mv = viewMatrix * w;
    vDepth = -mv.z;
    gl_Position = projectionMatrix * mv;
  }`,
  fragment: `
  uniform vec3 uFogColor;
  uniform vec2 uFog;
  uniform vec4 uRect;
  uniform float uIsland;
  varying vec3 vW;
  varying float vDepth;
  varying vec3 vN;
  float line(float v, float period, float width) {
    float f = abs(fract(v / period + 0.5) - 0.5) * period;
    float w = max(fwidth(v), 1e-5) * width;
    return 1.0 - smoothstep(0.0, w, f);
  }
  void main() {
    vec3 col;
    if (uIsland > 0.5) {
      vec2 c = uRect.xy + uRect.zw * 0.5;
      vec2 rel = (vW.xz - c) / (uRect.zw * 0.5);
      if (vN.y > 0.5) {
        float edge = min(uRect.z * 0.5 - abs(vW.x - c.x), uRect.w * 0.5 - abs(vW.z - c.y));
        col = mix(vec3(0.062, 0.078, 0.13), vec3(0.045, 0.056, 0.095), smoothstep(0.2, 1.4, length(rel)));
        col += 0.018 * max(line(vW.x, 10.0, 1.0), line(vW.z, 10.0, 1.0));
        float w = max(fwidth(edge), 1e-4);
        col += vec3(0.09, 0.12, 0.2) * (1.0 - smoothstep(0.0, w * 1.5, edge));
      } else {
        col = vec3(0.03, 0.036, 0.062) * mix(0.6, 1.0, smoothstep(-0.6, 0.0, vW.y));
      }
    } else {
      float r = length(vW.xz) / 260.0;
      col = mix(vec3(0.034, 0.041, 0.07), vec3(0.024, 0.027, 0.05), smoothstep(0.0, 1.0, r));
      col += 0.012 * max(line(vW.x, 20.0, 1.0), line(vW.z, 20.0, 1.0)) * (1.0 - smoothstep(0.3, 1.2, r));
    }
    col = mix(col, uFogColor, smoothstep(uFog.x, uFog.y, vDepth));
    gl_FragColor = vec4(col, 1.0);
  }`,
});
