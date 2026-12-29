import { atlasEncoding } from "./atlasEncoding.mjs";

const index = (rows) => new Map(rows.map((row, i) => [row.name, i]));
const TYPE = new Map(atlasEncoding.edgeTypes.map((name, i) => [name, i]));
const KIND = index(atlasEncoding.tunnelKind);
const LIFE = index(atlasEncoding.lifecycle);
const STRENGTH = index(atlasEncoding.strength);
const RETIRED = LIFE.get("retired");

// A room payload's edges (wire rows {source, target, edgeType, kind?,
// lifecycle?, strength?, contested?, retired?, endorsed?}) → typed columns.
// idIndex maps a drawer id to its index in the payload's drawers; an edge
// whose endpoint is not a loaded drawer, or whose edgeType is not tunnel,
// kgFact or nmf_bond, is dropped. type is the atlasEncoding.edgeTypes index;
// kind, lifecycle and strength are atlasEncoding row indices, -1 when the
// word is absent or unknown; a retired tunnel's lifecycle is "retired"
// whatever its word.
export function atlasDecodeEdges(edges, idIndex) {
  const n = edges.length;
  const out = {
    count: 0, src: new Uint32Array(n), dst: new Uint32Array(n), type: new Uint8Array(n),
    kind: new Int8Array(n), lifecycle: new Int8Array(n), strength: new Int8Array(n),
    contested: new Uint8Array(n), endorsed: new Uint8Array(n),
  };
  for (const edge of edges) {
    const s = idIndex.get(edge.source), d = idIndex.get(edge.target), type = TYPE.get(edge.edgeType);
    if (s === undefined || d === undefined || type === undefined) continue;
    const k = out.count++;
    out.src[k] = s;
    out.dst[k] = d;
    out.type[k] = type;
    out.kind[k] = KIND.get(edge.kind) ?? -1;
    out.lifecycle[k] = edge.retired === true ? RETIRED : LIFE.get(edge.lifecycle) ?? -1;
    out.strength[k] = STRENGTH.get(edge.strength) ?? -1;
    out.contested[k] = edge.contested === true ? 1 : 0;
    out.endorsed[k] = edge.endorsed === true ? 1 : 0;
  }
  for (const column of ["src", "dst", "type", "kind", "lifecycle", "strength", "contested", "endorsed"]) {
    out[column] = out[column].subarray(0, out.count);
  }
  return out;
}
