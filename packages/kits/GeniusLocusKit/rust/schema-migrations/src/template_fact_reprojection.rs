//! Template-fact re-projection (CONTRACT C15, contract 2.0.0 C1b). The stored
//! searchable triple of a template fact is data in the template library, so a
//! new library changes the stored subject, predicate and object.
//!
//! For every `kg_fact_canonical_values` row whose canonical value carries a
//! template payload, a payload whose fields are v3 names (some key is not a
//! field of the installed template) is first converted to v4 fields through the
//! installed template's `slot_map`, `fixed` map and extras
//! (`FactTemplateDefinition::converted_fields`, equal to the model lab's
//! reference implementation in `shared/common/shapes.py` `to_v4`); a payload
//! already in v4 fields is kept. The installed library's projection
//! (`template_canonical`) of that payload then gives the
//! subject, predicate, object, shape and normalised value. A changed fact is
//! rewritten in one transaction: `kg_facts` subject, predicate, object and
//! `searchProjection` (rebuilt with no aliases, as template facts carry none;
//! the version token is unchanged, so the search projection backfill would
//! never repair it), operational bit 14 cleared when an active fact's triple
//! changed (its span vectors are stale; a retired fact keeps it for the
//! retired-fact sweep), and the canonical row's shape, normalised value and
//! canonical payload, whose template payload carries the converted fields and
//! the installed library's digest (it now holds that library's fields, and the
//! storage guard checks the digest against it). A payload only re-projected
//! keeps its digest. The payload's other keys (template, variant, parent, bit,
//! provenance) are kept. Fact ids, evidence and the template mask are never touched, and
//! derivation artifacts stay as recorded history. A second pass rewrites
//! nothing: a converted payload's keys are all fields of its template, so it is
//! not converted again.
//!
//! Only facts whose derivation result is accepted in this estate
//! (`derivation_acceptance` names the fact's `derivation_result_id`) are
//! re-projected. A fact a peer synced ahead of its result is left as the
//! artifact recorded it, because the receiver accepts the result only while the
//! stored rows equal the artifact; the next upgrade after acceptance
//! re-projects it.
//!
//! Not a format capsule: the installed library changes independently of the
//! estate format, so `mootx01 upgrade` runs this on every invocation that
//! resolves an installed selector package.

mod failure;
mod reproject;
mod reproject_template_facts;
mod template_fact_reprojection_error;
mod template_fact_reprojection_report;

pub use reproject_template_facts::reproject_template_facts;
pub use template_fact_reprojection_error::TemplateFactReprojectionError;
pub use template_fact_reprojection_report::TemplateFactReprojectionReport;
