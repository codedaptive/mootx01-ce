import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasNum } from "./atlasNum.mjs";

// Inspector rows for drawer i's loaded edges (columns from atlasDecodeEdges):
// tunnels counted by kind and lifecycle, most first (ties in first-seen
// order), then the contested and endorsed tunnels, fact edges and lattice bonds.
export function atlasDrawerEdgeLines(edges, i) {
  const tally = new Map();
  let facts = 0, lattice = 0, contested = 0, endorsed = 0;
  for (let j = 0; j < edges.count; j++) {
    if (edges.src[j] !== i && edges.dst[j] !== i) continue;
    if (edges.type[j] === 1) facts++;
    else if (edges.type[j] === 2) lattice++;
    else {
      const kind = atlasEncoding.tunnelKind[edges.kind[j]]?.name ?? "tunnel";
      const life = atlasEncoding.lifecycle[edges.lifecycle[j]]?.name;
      const key = life ? kind + " " + life : kind;
      tally.set(key, (tally.get(key) || 0) + 1);
      contested += edges.contested[j];
      endorsed += edges.endorsed[j];
    }
  }
  const tunnels = [...tally.entries()].sort((p, q) => q[1] - p[1]).map(([key, n]) => key + " " + n).join(", ");
  return [["tunnels", tunnels || "none loaded"], ["contested", atlasNum(contested)], ["endorsed", atlasNum(endorsed)],
    ["fact edges", atlasNum(facts)], ["lattice", atlasNum(lattice)]];
}
