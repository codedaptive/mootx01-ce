//! The values a parameter takes when the caller omits it: one constant per
//! optional `moot_recall_composed` argument (`combine`, `sequence.split`,
//! `sequence.unit_order`, `sequence.newest_first`, `select.aggregate`,
//! `select.revisions`, `limit`, `unit_budget_chars`). They are one family of
//! constants with one purpose, so they share this file.
use cognition_kit::composed_recall::GatherCombine;
use genius_locus_kit::composed_recall_operators::{ScoreAggregate, SplitRule, UnitOrder};

/// `combine`: every source's ids, each once.
pub const COMBINE: GatherCombine = GatherCombine::Union;
/// `sequence.split`: one unit holding every row.
pub const SPLIT: SplitRule = SplitRule::Whole {};
/// `sequence.unit_order`: units ordered by their latest member.
pub const UNIT_ORDER: UnitOrder = UnitOrder::LastTime;
/// `sequence.newest_first`: newest unit first, the order `pick` reads.
pub const NEWEST_FIRST: bool = true;
/// `select.aggregate`: a unit scores its best member.
pub const AGGREGATE: ScoreAggregate = ScoreAggregate::Max;
/// `select.revisions`: explicit revisions are not applied.
pub const REVISIONS: bool = false;
/// `limit`: one unit, the answer a `latest` pick gives.
pub const LIMIT: i64 = 1;
/// `unit_budget_chars`: per-unit body budget in Unicode scalars, large
/// enough for a whole multi-exchange session.
pub const UNIT_BUDGET_CHARS: i64 = 10_000;
