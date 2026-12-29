// MAGNITUDE_KEYS: the developer log's magnitudes keys, in print order.

/// The `magnitudes` keys in the order the log prints them.
#[cfg(feature = "developer")]
pub const MAGNITUDE_KEYS: [&str; 10] = ["locus", "bm25", "vector", "dense", "fieldFit", "coOccurrence",
                                        "temporal", "graph", "preference", "final"];
