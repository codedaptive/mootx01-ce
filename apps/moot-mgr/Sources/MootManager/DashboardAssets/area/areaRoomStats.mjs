import { atlasEncoding } from "../atlas/atlasEncoding.mjs";
import { atlasTier } from "../atlas/atlasTier.mjs";

const TRUST = new Set(atlasEncoding.trust.map((t) => t.name));
const STATE = new Set(Object.values(atlasEncoding.state).flat());
const KIND = new Set(atlasEncoding.tunnelKind.map((k) => k.name));
const LIFECYCLE = new Set(atlasEncoding.lifecycle.map((l) => l.name));
const word = (set, value) => (set.has(value) ? value : "n/a");
const bump = (map, key) => map.set(key, (map.get(key) || 0) + 1);

// A tunnel's lifecycle as the stats count it: contested wins, then the
// retired flag (which overrides the word), then the wire word.
function lifecycleOf(edge) {
  if (edge.contested === true) return "contested";
  if (edge.retired === true) return "retired";
  return word(LIFECYCLE, edge.lifecycle);
}

// The inspector's tallies for an open room's loaded drawers and edges. Every
// key is a wire word or "n/a" (absent or unknown), never an id or a label:
// trust, state, sensitivity (its tier) per drawer; kinds and lifecycle per
// tunnel. Only edges with both ends among the drawers count, as only those
// are drawn. communities counts the distinct communityIds (0 is none) and
// singletons those held by one drawer.
export function areaRoomStats(drawers, edges) {
  const stats = {
    trust: new Map(), state: new Map(), sensitivity: new Map(), kinds: new Map(), lifecycle: new Map(),
    contested: 0, tunnels: 0, kgFacts: 0, lattice: 0, communities: 0, singletons: 0,
  };
  const community = new Map();
  for (const d of drawers) {
    bump(stats.trust, word(TRUST, d.trust));
    bump(stats.state, word(STATE, d.state));
    const tier = atlasTier(d.sensitivity);
    bump(stats.sensitivity, tier === "unknown" ? "n/a" : tier);
    if (d.communityId) bump(community, d.communityId);
  }
  stats.communities = community.size;
  for (const n of community.values()) if (n === 1) stats.singletons++;
  const loaded = new Set(drawers.map((d) => d.id));
  for (const e of edges) {
    if (!loaded.has(e.source) || !loaded.has(e.target)) continue;
    if (e.edgeType === "kgFact") stats.kgFacts++;
    else if (e.edgeType === "nmf_bond") stats.lattice++;
    else if (e.edgeType === "tunnel") {
      stats.tunnels++;
      if (e.contested === true) stats.contested++;
      bump(stats.kinds, word(KIND, e.kind));
      bump(stats.lifecycle, lifecycleOf(e));
    }
  }
  return stats;
}
