//! The pure atomics of composed recall (DECISION_REVISION_TRACE_RECALL § 3):
//! the value types the three slots pass between them, and the operators that
//! compute over values already read: `order`, `split`, `order_units`, the
//! per-unit aggregation the score verbs share, `threshold`, the revision rule
//! and `pick`. Nothing here reads an estate; the handle-scoped verbs that do
//! (chain walk, bound, tunnels among, the three score reads, revisions,
//! hydration) live in `composed_recall_verbs.rs` and hand their reads to
//! these functions.
//!
//! Rules every operator keeps:
//! - deterministic: no clock is read; `as_of` is a parameter; ties break by
//!   id ascending in UTF-8 byte order;
//! - a score only decides membership: `threshold` keeps a subset and never
//!   reorders, `pick` reads the order the sequence produced;
//! - drawer ids compare case-insensitively (estates may store UUIDs in
//!   either case), and every returned id keeps the spelling it arrived with.
//!
//! The parameter enums serialize as `{"case":{"label":value}}` for a case with
//! associated values, `{"case":{}}` for one without, the string for a raw-value
//! enum, and the raw integer for a `TunnelKind`. `ComposedRow` and `ComposedUnit`
//! carry epoch seconds and are not a wire format.

mod apply_revisions;
mod chain_walk_ceiling;
mod composed_hydration;
mod composed_member_body;
mod composed_recall_error;
mod composed_revision_row;
mod composed_row;
mod composed_unit;
mod composed_unit_body;
mod fact_matches_per_fact;
mod fact_seed_depth;
mod order;
mod order_units;
mod pick;
mod pick_mode;
mod score_aggregate;
mod score_signal;
mod score_units;
mod sequence_key;
mod split;
mod split_rule;
mod threshold;
mod unit_order;
mod unit_threshold;
mod budgeted;
mod first_id;
/// Serde for a `TunnelKind` as its raw integer.
mod tunnel_kind_raw;

pub use apply_revisions::apply_revisions;
pub use chain_walk_ceiling::CHAIN_WALK_CEILING;
pub use composed_hydration::ComposedHydration;
pub use composed_member_body::ComposedMemberBody;
pub use composed_recall_error::ComposedRecallError;
pub use composed_revision_row::ComposedRevisionRow;
pub use composed_row::ComposedRow;
pub use composed_unit::ComposedUnit;
pub use composed_unit_body::ComposedUnitBody;
pub use fact_matches_per_fact::FACT_MATCHES_PER_FACT;
pub use fact_seed_depth::FACT_SEED_DEPTH;
pub use order::order;
pub use order_units::order_units;
pub use pick::pick;
pub use pick_mode::PickMode;
pub use score_aggregate::ScoreAggregate;
pub use score_signal::ScoreSignal;
pub use score_units::score_units;
pub use sequence_key::SequenceKey;
pub use split::split;
pub use split_rule::SplitRule;
pub use threshold::threshold;
pub use unit_order::UnitOrder;
pub use unit_threshold::UnitThreshold;
pub(crate) use budgeted::budgeted;
