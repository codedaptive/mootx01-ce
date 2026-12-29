// The atlas's encoding tables, which the legend and the renderer both read, so
// the legend's swatches and names come from the same values as the drawing.
// Names are the topology wire's words (NeuronKit's TopologyWireSpelling); a
// row's index is its bit in the arc shader's kind and lifecycle masks.
export const atlasEncoding = Object.freeze({
  trust: [
    { name: "verbatim", color: "#ffd166" }, { name: "observed", color: "#06d6a0" },
    { name: "imported", color: "#4cc9f0" }, { name: "canonical", color: "#f8f9fa" },
    { name: "derived", color: "#b388ff" }, { name: "proposed", color: "#ff8fab" },
    { name: "ambient", color: "#6c757d" },
  ],
  tunnelKind: [
    { name: "supersedes", color: "#f4a261" }, { name: "references", color: "#8ecae6" },
    { name: "blocks", color: "#e9c46a" }, { name: "validates", color: "#52b788" },
    { name: "contradicts", color: "#ff3b30" }, { name: "derivesFrom", color: "#b388ff" },
    { name: "covers", color: "#48bfe3" }, { name: "elaborates", color: "#90be6d" },
    { name: "respondsTo", color: "#ff9ebb" }, { name: "parent", color: "#adb5bd" },
  ],
  // The wire's four lifecycle words, then "retired" for a tunnel whose retired
  // flag is set (it overrides the word). dash and gap are world units along the
  // arc; 0 is solid.
  lifecycle: [
    { name: "active", dash: 0, gap: 0, alpha: 1.0, widthScale: 1.0 },
    { name: "proposed", dash: 0.6, gap: 0.4, alpha: 0.9, widthScale: 1.0 },
    { name: "withdrawn", dash: 0.15, gap: 0.35, alpha: 0.45, widthScale: 1.0 },
    { name: "superseded", dash: 0, gap: 0, alpha: 0.3, widthScale: 0.8 },
    { name: "retired", dash: 0, gap: 0, alpha: 0.22, widthScale: 0.6 },
  ],
  // width in CSS px.
  strength: [
    { name: "weak", width: 1.0 }, { name: "normal", width: 1.6 },
    { name: "strong", width: 2.4 }, { name: "loadBearing", width: 3.6 },
  ],
  // A decoded edge's type is its index here (atlasDecodeEdges).
  edgeTypes: ["tunnel", "kgFact", "nmf_bond"],
  edgeType: { tunnel: "#ffb454", kgFact: "#5b8def", nmf_bond: "#c9a227" },
  // Drawer state words by glyph class (atlasStateClass).
  state: {
    live: ["active", "accepted"], pending: ["pending"], contested: ["contested"],
    ended: ["superseded", "decayed", "withdrawn", "expired", "rejected"], tombstoned: ["tombstoned"],
  },
  // Confidence words and the fact ring's alpha (atlasBandAlpha).
  confidence: [
    { name: "null", alpha: 0.25 }, { name: "low", alpha: 0.4 }, { name: "medium", alpha: 0.6 },
    { name: "high", alpha: 0.8 }, { name: "verified", alpha: 1.0 },
  ],
  // Colour-by-state hues; the glyph already shows the state class, so these
  // serve only the "state" colour mode.
  stateHues: { live: "#52b788", pending: "#4cc9f0", contested: "#ff3b30", ended: "#7d8590", tombstoned: "#3b4050" },
  // Colour-by-code: one hue per FDC main class (the code's first digit).
  codeHues: ["#ff8c00", "#ffd166", "#06d6a0", "#4cc9f0", "#b388ff", "#ff8fab", "#90be6d", "#f4a261", "#48bfe3", "#e9c46a"],
  // A drawer with no colour in the current mode.
  grey: "#5a6070",
  sensitivity: { elevated: "#e0a03a", restricted: "#9d7bff", secret: "#ff4d8d" },
  contested: "#ff3b30",
  event: { capture: "#ff8c00" },
});
