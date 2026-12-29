// brain/conflict_projection_pass/conflict_key.rs — the canonical scoped key
// of a fact's subject under a rule.

use substrate_ml::conflict_projection::normalize;

/// Canonical scoped key for a fact's subject under a rule:
/// `<domain>:<canonical subject>` where domain is the ruleID's second
/// dot-component (`dim.person.employer` → `person`) and the canonical
/// subject is NFC + trimmed + whitespace-collapsed + lowercased. The
/// scope policy is exact-equal on this string (M0 §2), so two spellings
/// of one entity collide only when their canonical forms match — entity
/// RESOLUTION stays out of scope.
pub fn conflict_key(rule_id: &str, subject: &str) -> String {
    let domain = rule_id.split('.').nth(1).unwrap_or("unknown");
    format!("{domain}:{}", normalize::enum_token(subject))
}
