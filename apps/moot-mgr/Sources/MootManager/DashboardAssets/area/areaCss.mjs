// A palette colour [r, g, b] in 0..1 as a CSS colour, with alpha a when given.
export function areaCss(rgb, a) {
  const c = (v) => Math.round(Math.max(0, Math.min(1, v)) * 255);
  return a == null ? `rgb(${c(rgb[0])},${c(rgb[1])},${c(rgb[2])})` : `rgba(${c(rgb[0])},${c(rgb[1])},${c(rgb[2])},${a})`;
}
