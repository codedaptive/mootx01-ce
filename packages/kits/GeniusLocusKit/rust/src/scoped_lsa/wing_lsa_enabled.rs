// scoped_lsa/wing_lsa_enabled.rs — the switch that keeps wing LSA off, and its known
// defects.

/// Wing LSA is off: LSA moves to chests, and until that
/// lands the import tail, the dreaming THETA/ALPHA triggers and moot_reindex
/// do not build or maintain the wing basis. The kit functions stay callable
/// (tests).
///
/// KNOWN DEFECTS, to fix before this is turned back on or as part of the
/// chest LSA rewrite that replaces it (measured on a 1,177,023-drawer estate):
///   1. The corpus basis retrain still trains a per-wing `lsa-v1/<wing>`
///      provider slot for every wing, so wing LSA work happens through the
///      retrain path even while this switch is off.
///   2. Publishing a shadow generation (`publishShadowGeneration` /
///      `publish_shadow_generation`) rebuilds the whole binary index from the
///      vectors table, once per published wing basis: 575 wings meant 575 full
///      rebuilds.
///   3. Building a wing basis reads every drawer of the wing; a reindex over all
///      wings reads the whole estate.
pub const WING_LSA_ENABLED: bool = false;
