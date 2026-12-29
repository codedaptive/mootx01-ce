//! AssociationRules and AprioriRules, the "what co-occurs with what" recipe
//! family (Analytics).
//!
//! ## AssociationRules
//!
//! Recalls a set of drawers, projects each drawer's categorical facets
//! (room, kind, channel, sensitivity) into a per-call label vocabulary,
//! builds the co-occurrence matrix O from the recalled set, and surfaces
//! SubstrateML's pairwise association-rule mining.
//!
//! Layer discipline (SPEC § 7 B-1/B-2, § 9 I-1/I-2): the recipe only SEQUENCES.
//!   - Estate read: one `coord.recall` call.
//!   - Label projection: derive the substrate's categorical facets as
//!     lowercase camelCase canonical strings (the facet enum's Swift case name;
//!     facet set in SPEC § 4.3), not Rust Debug names.
//!   - MatrixO build: accumulate co-occurrence via `MatrixO::apply_row`.
//!   - Rule mining: one `mine_association_rules` call — the engine owns
//!     all metric computation; the recipe shapes inputs and relabels outputs.
//!
//! Packed-item mapping:
//!   1. Collect distinct labels from all recalled drawers, sorted
//!      alphabetically. Label format: "kind:{caseName}", "channel:{caseName}",
//!      "sensitivity:{caseName}", "room:{roomString}" using lowercase camelCase
//!      canonical names.
//!   2. Assign field index 0..N-1 (N ≤ 64). If N > 64, cap at 64 and set
//!      `label_overflow = true`. `value` is always 1 (presence item).
//!   3. Build MatrixO: for each drawer, call `apply_row(1, &field_values)`.
//!   4. Call `mine_association_rules(matrix, drawer_count as i64, thresholds)`.
//!   5. Relabel Item.field indices back to label strings.
//!
//! Overflow rule: if sorted unique label count > 64, only the first 64 labels
//! (alphabetical order) are indexed; overflow labels are silently dropped per
//! row. Total and deterministic within a call.
//!
//! Read-only: no write verb. Capability gate: `AssociationRuleMining`.
//!
//! ## AprioriRules
//!
//! Multi-antecedent association-rule mining over the estate's audit log.
//!
//! Delegates entirely to `EstateCoordinator::mine_apriori_rules` which
//! replays the estate's LocusKit audit trail into a `UnifiedAuditLog`,
//! converts each `UnifiedAuditEntry` to a `RowAuditEntry`, builds
//! `RowAttributeView` rows, and runs `SubstrateML::mine_apriori_rules`. No label
//! projection is needed: the engine works on `Item` attributes derived from the
//! `RowAttributeView` factory.
//!
//! The recipe's output preserves the engine's `AprioriRule` values verbatim
//! so callers can inspect all five metrics and the full multi-item antecedent
//! list.
//!
//! Read-only: no write verb. Capability gate: `AssociationRuleMining`.

mod apriori_rules_output;
mod association_exemplar_cap;
mod association_labels;
mod association_rule_result;
mod association_rules_output;
mod run_apriori_rules;
mod run_association_rules;

pub use apriori_rules_output::AprioriRulesOutput;
pub use association_exemplar_cap::ASSOCIATION_EXEMPLAR_CAP;
pub use association_rule_result::AssociationRuleResult;
pub use association_rules_output::AssociationRulesOutput;
pub use run_apriori_rules::run_apriori_rules;
pub use run_association_rules::run_association_rules;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
