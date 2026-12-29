// The area map's colours as [r, g, b] in 0..1, keyed by the topology wire's
// words. trustRgb and kindRgb read a word and fall back for an absent or
// unknown one, so a word the wire adds later still draws.
const trust = Object.freeze({
  verbatim: [0.96, 0.94, 0.86],   // ivory
  observed: [0.47, 0.82, 1.00],   // sky
  imported: [0.45, 0.55, 1.00],   // indigo
  canonical: [0.26, 1.00, 0.68],  // mint
  derived: [0.78, 0.56, 1.00],    // violet
  proposed: [1.00, 0.78, 0.36],   // amber
  ambient: [0.34, 0.35, 0.44],    // slate: the floor tier, the least visible
});

// Tunnel kinds by family: sequence warm, evidence green and teal, structure
// cool; contradicts is the one red.
const kind = Object.freeze({
  supersedes: [1.00, 0.60, 0.22],
  respondsTo: [1.00, 0.84, 0.42],
  blocks: [0.96, 0.44, 0.20],
  references: [0.40, 0.86, 0.80],
  validates: [0.42, 1.00, 0.52],
  derivesFrom: [0.30, 0.80, 0.55],
  covers: [0.36, 0.56, 0.98],
  elaborates: [0.70, 0.56, 1.00],
  parent: [0.80, 0.84, 0.96],
  contradicts: [1.00, 0.22, 0.36],
});

export const areaPalette = Object.freeze({
  trust,
  kind,
  red: [1.00, 0.22, 0.36],        // contested
  tunnel: [1.00, 0.55, 0.10],     // tunnel bridges (the dashboard's orange accent)
  kgFact: [0.23, 0.66, 1.00],     // kgFact bridges and edges (the blue accent)
  lattice: [1.00, 0.72, 0.30],    // nmf_bond edges
  floor: [0.30, 0.38, 0.62],      // wing floors, before the recency tint
  // Recency heat stops [u, rgb]: 200 days or more (deep blue), weeks (blue),
  // days (white), now (orange).
  heat: Object.freeze([
    [0, [0.16, 0.20, 0.40]], [0.55, [0.22, 0.58, 1.00]], [0.85, [0.92, 0.93, 0.96]], [1, [1.00, 0.55, 0.05]],
  ]),
  strengthAlpha: Object.freeze({ weak: 0.45, normal: 0.7, strong: 0.88, loadBearing: 1.0 }),
  trustRgb: (word) => (Object.hasOwn(trust, word) ? trust[word] : trust.ambient),
  kindRgb: (word) => (Object.hasOwn(kind, word) ? kind[word] : kind.references),
});
