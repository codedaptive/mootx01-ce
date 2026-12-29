//! The argument grammars of the lenses that take a wing, the estate, one
//! memory, a dataset, a limit or an anchor. They share one file because they
//! are one family: grammar table rows `grammar` picks from.
use super::grammar_type::Grammar;

pub(super) const KEYSTONES: Grammar = Grammar {
    allowed: &["wing", "topK", "keystoneOnly", "estate_id"],
    required: &["wing"],
    strings: &["wing", "topK", "keystoneOnly"],
    positive_integers: &[],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const WING: Grammar = Grammar {
    allowed: &["wing", "estate_id"],
    required: &["wing"],
    strings: &["wing"],
    positive_integers: &[],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const ASSOCIATION: Grammar = Grammar {
    allowed: &["wing", "seed_memory_id", "walkLength", "k", "estate_id"],
    required: &["wing", "seed_memory_id"],
    strings: &["wing", "walkLength", "k"],
    positive_integers: &[],
    uuids: &["seed_memory_id"],
    arrays: &[],
    bools: &[],
};
pub(super) const ESTATE: Grammar = Grammar {
    allowed: &["estate_id"],
    required: &[],
    strings: &[],
    positive_integers: &[],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const BIAS: Grammar = Grammar {
    allowed: &["reference", "estate_id"],
    required: &[],
    strings: &[],
    positive_integers: &[],
    uuids: &[],
    arrays: &["reference"],
    bools: &[],
};
pub(super) const DRIFT: Grammar = Grammar {
    allowed: &["splitAt", "estate_id"],
    required: &["splitAt"],
    strings: &["splitAt"],
    positive_integers: &[],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const MEMORY: Grammar = Grammar {
    allowed: &["memory_id", "estate_id"],
    required: &["memory_id"],
    strings: &[],
    positive_integers: &[],
    uuids: &["memory_id"],
    arrays: &[],
    bools: &[],
};
pub(super) const DATASET: Grammar = Grammar {
    allowed: &["dataset_id", "estate_id"],
    required: &[],
    strings: &[],
    positive_integers: &[],
    uuids: &["dataset_id"],
    arrays: &[],
    bools: &[],
};
pub(super) const LIMIT: Grammar = Grammar {
    allowed: &["limit", "estate_id"],
    required: &[],
    strings: &[],
    positive_integers: &["limit"],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
pub(super) const ANCHOR: Grammar = Grammar {
    allowed: &["anchor_memory_id", "limit", "estate_id", "mode"],
    required: &["anchor_memory_id"],
    strings: &["mode"],
    positive_integers: &["limit"],
    uuids: &["anchor_memory_id"],
    arrays: &[],
    bools: &[],
};
pub(super) const ANTICIPATE: Grammar = Grammar {
    allowed: &["targetKind", "limit", "estate_id"],
    required: &["targetKind"],
    strings: &["targetKind"],
    positive_integers: &["limit"],
    uuids: &[],
    arrays: &[],
    bools: &[],
};
