import { areaPalette } from "./areaPalette.mjs";

const FAMILY = Object.freeze({ tunnel: "tunnel", kgFact: "kgFact", nmf_bond: "lattice" });
const GHOST = [0.5, 0.5, 0.55];

function toward(rgb, target, t) {
  return [rgb[0] + (target[0] - rgb[0]) * t, rgb[1] + (target[1] - rgb[1]) * t, rgb[2] + (target[2] - rgb[2]) * t];
}

function tunnel(edge) {
  if (edge.contested === true) return { family: "tunnel", rgb: areaPalette.red, alpha: 0.95, style: 2 };
  const rgb = areaPalette.kindRgb(edge.kind);
  if (edge.retired === true || edge.lifecycle === "retired") {
    return { family: "tunnel", rgb: toward(rgb, GHOST, 0.6), alpha: 0.10, style: 0 };
  }
  if (edge.lifecycle === "proposed") return { family: "tunnel", rgb, alpha: 0.85, style: 1 };
  if (edge.lifecycle === "withdrawn") return { family: "tunnel", rgb: toward(rgb, GHOST, 0.5), alpha: 0.22, style: 3 };
  const strength = Object.hasOwn(areaPalette.strengthAlpha, edge.strength) ? edge.strength : "normal";
  return { family: "tunnel", rgb, alpha: 0.6 * areaPalette.strengthAlpha[strength], style: 0 };
}

// How one wire edge of an open room draws: { family, rgb, alpha, style }.
// family is "tunnel", "kgFact", "lattice" (an nmf_bond) or null for an edge
// type the page does not draw. style is the line shader's: 0 solid, 1
// marching dashes, 2 pulse, 3 dotted. A tunnel is coloured by its kind (an
// unknown kind as references) and lit by its strength; a contested tunnel wins
// over every lifecycle (red pulse: the signal to review); a retired one (the
// retired flag, which overrides the word) is a faint grey ghost; proposed
// marches; withdrawn is dotted grey. kgFact and lattice arcs carry alpha 1:
// their brightness is set per room by how many there are, so many bonds read
// as haze rather than a white disc.
export function areaTunnelStyle(edge) {
  const family = Object.hasOwn(FAMILY, edge.edgeType) ? FAMILY[edge.edgeType] : null;
  if (family === "tunnel") return tunnel(edge);
  if (family === null) return { family, rgb: GHOST, alpha: 0, style: 0 };
  return { family, rgb: areaPalette[family], alpha: 1, style: 0 };
}
