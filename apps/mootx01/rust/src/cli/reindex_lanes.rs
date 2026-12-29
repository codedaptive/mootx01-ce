//! `REINDEX_LANES`: the lane table `parse_reindex` checks `--lane` against.

/// The lanes `mootx01 reindex --lane` accepts. `keyword` is the only one: the
/// full derived rebuild runs through `moot_reindex` and `mootx01 upgrade`.
pub const REINDEX_LANES: &[&str] = &["keyword"];
