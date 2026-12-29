//! The argument grammars of the list and recall operations. They share one
//! file because they are one family: the grammar table rows `grammar` picks
//! from for the recall verbs.
use super::grammar_type::Grammar;

pub(super) const LIST: Grammar = Grammar {
    allowed: &["verbose", "estate_id"],
    required: &[],
    strings: &[],
    positive_integers: &[],
    uuids: &[],
    arrays: &[],
    bools: &["verbose"],
};
pub(super) const PRECISE: Grammar = Grammar {
    allowed: &[
        "query",
        "limit",
        "pool",
        "composition",
        "filter",
        "wing",
        "estate_id",
    ],
    required: &["query"],
    strings: &["query", "composition", "filter", "wing"],
    positive_integers: &["limit", "pool"],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const TEMPORAL: Grammar = Grammar {
    allowed: &[
        "query",
        "window",
        "from",
        "to",
        "limit",
        "pool",
        "grab",
        "filter",
        "wing",
        "estate_id",
    ],
    required: &["query"],
    strings: &["query", "window", "from", "to", "grab", "filter", "wing"],
    positive_integers: &["limit", "pool"],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const CONNECTED: Grammar = Grammar {
    allowed: &["query", "limit", "depth", "filter", "wing", "estate_id"],
    required: &["query"],
    strings: &["query", "filter", "wing"],
    positive_integers: &["limit", "depth"],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
// cue names the neighbourhood, query is searched inside it; both required.
pub(super) const SCOPED: Grammar = Grammar {
    allowed: &["cue", "query", "limit", "filter", "wing", "estate_id"],
    required: &["cue", "query"],
    strings: &["cue", "query", "filter", "wing"],
    positive_integers: &["limit"],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
// The three slots are required (no presets); `combine`, `sequence` and
// `select` are decoded with the nested grammar in `composed_recall_arguments`.
// No `filter`: the lifecycle is the recall default, narrowed by `wing` and the
// start_date / end_date window.
pub(super) const COMPOSED: Grammar = Grammar {
    allowed: crate::v2::composed_recall_arguments::KEYS,
    required: &["query", "gather", "sequence", "select"],
    strings: &["query", "combine", "wing"],
    positive_integers: &["limit", "unit_budget_chars"],
    uuids: &[],
    arrays: &["gather"],
    bools: &[],
};
pub(super) const SHAPED: Grammar = Grammar {
    // frontier_k: candidate-pool depth override.
    // The shaped-recall engine clamps the value to [64, 256]; absent uses the default formula.
    // room: a room name inside `wing` (it narrows the same filter the wing
    // does); room_id stays the topic_routed preset's room UUID.
    allowed: &["query", "preset", "limit", "filter", "wing", "frontier_k", "estate_id", "signal", "mode", "expand", "wing_id", "room_id", "room"],
    required: &["query"],
    strings: &["query", "preset", "filter", "wing", "mode", "expand", "room"],
    positive_integers: &["limit", "frontier_k"],
    uuids: &["wing_id", "room_id"],
    arrays: &[],
    bools: &[],
};
pub(super) const RECALL: Grammar = Grammar {
    allowed: &["query", "limit", "filter", "wing", "estate_id", "echo_query"],
    required: &["query"],
    strings: &["query", "filter", "wing"],
    positive_integers: &["limit"],
    uuids: &[],
    arrays: &[],
    bools: &["echo_query"],
};
pub(super) const DISTILLED_RECALL: Grammar = Grammar {
    allowed: &["query", "limit", "filter", "wing", "estate_id", "compression", "target_tokens", "compression_work_limit", "preservation", "echo_query"],
    required: &["query"],
    strings: &["query", "filter", "wing", "compression", "preservation"],
    positive_integers: &["limit", "target_tokens", "compression_work_limit"],
    uuids: &[],
    arrays: &[],
    bools: &["echo_query"],
};
