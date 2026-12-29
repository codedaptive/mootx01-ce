//! The argument grammars of the lenses that take a successor anchor, a
//! comparison estate, a dataset, concepts, time windows or fields. They share
//! one file because they are one family: grammar table rows `grammar` picks
//! from.
use super::grammar_type::Grammar;

pub(super) const SUCCESSORS: Grammar = Grammar {
    allowed: &["wing", "anchor_memory_id", "limit", "estate_id"],
    required: &["wing", "anchor_memory_id"],
    strings: &["wing"],
    positive_integers: &["limit"],
    uuids: &["anchor_memory_id"],
    arrays: &[],
    bools: &[],
};
pub(super) const COMPARISON: Grammar = Grammar {
    allowed: &["comparison_estate_id", "estate_id"],
    required: &["comparison_estate_id"],
    strings: &[],
    positive_integers: &[],
    uuids: &["comparison_estate_id"],
    arrays: &[],
    bools: &[],
};
pub(super) const ASSOCIATIONS: Grammar = Grammar {
    allowed: &["dataset_id", "limit", "estate_id"],
    required: &[],
    strings: &[],
    positive_integers: &["limit"],
    uuids: &["dataset_id"],
    arrays: &[],
    bools: &[],
};
pub(super) const CONCEPTS: Grammar = Grammar {
    allowed: &["recall_limit", "limit", "estate_id"],
    required: &[],
    strings: &[],
    positive_integers: &["recall_limit", "limit"],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const MOMENT: Grammar = Grammar {
    allowed: &[
        "windowStart",
        "windowEnd",
        "comparison_windows",
        "estate_id",
    ],
    required: &["windowStart", "windowEnd"],
    strings: &["windowStart", "windowEnd", "comparison_windows"],
    positive_integers: &[],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const RHYTHM: Grammar = Grammar {
    allowed: &[
        "bit",
        "bucketSeconds",
        "bucketCount",
        "endingAt",
        "estate_id",
    ],
    required: &["bit", "bucketSeconds", "bucketCount", "endingAt"],
    strings: &["bit", "bucketSeconds", "bucketCount", "endingAt"],
    positive_integers: &[],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const PRECEDENCE: Grammar = Grammar {
    allowed: &[
        "windowStart",
        "windowEnd",
        "targetField",
        "targetValue",
        "estate_id",
    ],
    required: &["windowStart", "windowEnd", "targetField", "targetValue"],
    strings: &["windowStart", "windowEnd", "targetField", "targetValue"],
    positive_integers: &[],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const COMPLEXITY: Grammar = Grammar {
    allowed: &["fieldA", "fieldB", "dataset_id", "estate_id"],
    required: &["fieldA"],
    strings: &["fieldA", "fieldB"],
    positive_integers: &[],
    uuids: &["dataset_id"],
    arrays: &[],
    bools: &[],
};
