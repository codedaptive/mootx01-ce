// verb_names.rs: the nine verb method names the GLK surface publishes.

/// The nine verb method names the GLK surface publishes. Order matters:
/// the parity test (`tests/verb_parity.rs`) compares this list in order.
pub const VERB_NAMES: [&str; 9] = [
    "capture",
    "recall",
    "mutate",
    "withdraw",
    "expunge",
    "reanchor",
    "learn",
    "propose",
    "associate",
];
