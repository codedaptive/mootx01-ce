//! `ConflictRule`: a versioned dimension rule, with its private `Normalizer` alias.

use super::{ConflictCardinality, TypedConflictValue};

type Normalizer = fn(&str) -> Option<TypedConflictValue>;

/// A versioned dimension rule (SUBSTRATEML_SPEC §5.27, Registered
/// dimensions). v0.1 rules are code, not data.
#[derive(Clone)]
pub struct ConflictRule {
    pub rule_id: &'static str,
    pub version: u32,
    pub dimension: &'static str,
    pub cardinality: ConflictCardinality,
    pub normalize: Normalizer,
}
