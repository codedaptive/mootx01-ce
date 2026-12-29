//! Deterministic Contradiction Projection v0.1 — the substrate core
//! (contract: docs/reference/SUBSTRATEML_SPEC.md § 5.27). Pure value types and pure functions: no database, clock,
//! network, locale, or random dependency.
//!
//! The golden corpus pins byte-identical canonical values, outcome
//! classes, reason codes, and stable identities.
//!
//! Lexical `conflict_cue` output is candidate evidence for review, never proof.

mod conflict_cardinality;
mod conflict_claim_status;
mod conflict_outcome;
mod conflict_outcome_impl;
mod conflict_outcome_kind;
mod conflict_outcome_kind_impl;
mod conflict_reason;
mod conflict_reason_impl;
mod conflict_rule;
mod conflict_rule_registry;
mod conflict_rule_registry_impl;
mod conflict_signature;
mod conflict_signature_impl;
mod evaluate;
mod normalize_mod;
mod pair_id;
mod sha256_hex;
mod temporal_basis;
mod temporal_basis_impl;
mod typed_conflict_value;
mod typed_conflict_value_impl;
mod unknown_rule_id;

pub use conflict_cardinality::ConflictCardinality;
pub use conflict_claim_status::ConflictClaimStatus;
pub use conflict_outcome::ConflictOutcome;
pub use conflict_outcome_kind::ConflictOutcomeKind;
pub use conflict_reason::ConflictReason;
pub use conflict_rule::ConflictRule;
pub use conflict_rule_registry::ConflictRuleRegistry;
pub use conflict_signature::ConflictSignature;
pub use evaluate::evaluate;
pub use normalize_mod::normalize;
pub use pair_id::pair_id;
pub use sha256_hex::sha256_hex;
pub use temporal_basis::TemporalBasis;
pub use typed_conflict_value::TypedConflictValue;
pub use unknown_rule_id::UNKNOWN_RULE_ID;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_budget_ceiling_rule_refuses_overflow() {
        let registry = ConflictRuleRegistry::v01();
        let rule = registry.rule_for_dimension("decision:budget_ceiling").expect("registered rule");
        assert_eq!((rule.normalize)("9223372036854775807m"), None);
        assert_eq!((rule.normalize)("1,500k USD").map(|v| v.canonical_bytes()), Some("d:1500000".to_string()));
    }
}
