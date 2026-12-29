//! `reindex_kit_lanes`: the derived-signal lanes a `moot_reindex` runs.

/// The derived-signal lanes a `moot_reindex` runs for its `lanes` argument
/// (`all` or `dense`; anything but `dense` is taken as `all`). Wing LSA runs
/// for either argument while wing LSA is enabled, and never when it is off;
/// the lexicon runs for `all` alone. So `dense` gives `lsa` or nothing, and
/// `all` gives `lsa` then `lexicon`, or `lexicon` alone.
pub(super) fn reindex_kit_lanes(lanes: &str, wing_lsa_enabled: bool) -> Vec<String> {
    match (lanes == "dense", wing_lsa_enabled) {
        (true, true) => vec!["lsa".into()],
        (true, false) => Vec::new(),
        (false, true) => vec!["lsa".into(), "lexicon".into()],
        (false, false) => vec!["lexicon".into()],
    }
}
