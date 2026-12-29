// codechi:test rit
//! A guard decided on the exact copy never selects another spelling that would pass it.

use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_binding::{FactDerivationPublicationContext, FactDerivationPublicationDecision, FactDerivationSourceGuard};
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use locus_kit::kg_fact::KGFact;
use persistence_kit::row_store::RowStore;
use persistence_kit::types::TypedValue;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, Backend, BACKENDS, Lookup, lookup, plant_content, rows, set_column, Checks, operational};

// MARK: - 17. The exact copy decides; another spelling that would pass a guard is not selected

/// The source text, recipe and extracted fact the guarded fact-extraction gates name.
const EXTRACTED: &str = "Jack's birthday is June 20th.";
const RECIPE: &str = "recipe-r1";
const SCHEMA_VERSION: &str = "kgfact-extraction-v1";
const PUBLISHED_FACT: &str = "2a3b4c5d-6e7f-4a8b-9c0d-1e2f3a4b5c6d";

/// Activates `RECIPE` in the extractor model registry, as publication and the marks read it.
fn activate_recipe(h: &Lookup) {
    let models = FactExtractorModelStore::new(h.storage.clone());
    models
        .upsert(&FactExtractorModelRow {
            recipe_id: RECIPE.into(),
            provider_id: "test-provider".into(),
            model_id: "test-model".into(),
            model_version: "r1".into(),
            schema_version: SCHEMA_VERSION.into(),
            extractor_kind: "closure".into(),
            maximum_input_characters: 16_384,
            maximum_facts_per_source: 16,
            state_bitmap: 0,
        })
        .expect("upsert recipe");
    models.activate(RECIPE).expect("activate recipe");
}

/// A claim the extractor publishes from `source`, filed at the epoch.
fn claim(id: &str, source: &str) -> KGFact {
    let mut fact = KGFact::new(id.into(), "Jack".into(), "birthday".into(), "June 20th".into(), source.into(), NOW);
    fact.evidence_quote = "Jack's birthday is June 20th".into();
    fact.extractor_model_version = "r1".into();
    fact.extraction_schema_version = SCHEMA_VERSION.into();
    fact
}

/// A harness with `RECIPE` active and two physical copies of one source. The uppercase copy is the
/// caller's and fails a guard: its content is stale, or it is tombstoned. The lowercase copy holds the
/// extracted text and is live, so it would pass every guard.
fn guard_pair(backend: Backend, caller_tombstoned: bool) -> Lookup {
    let h = lookup(backend);
    activate_recipe(&h);
    let caller_content = if caller_tombstoned { EXTRACTED } else { "stale text" };
    plant_content(&h, VECTOR_UPPER, caller_content);
    plant_content(&h, VECTOR_LOWER, EXTRACTED);
    if caller_tombstoned {
        set_column(&h, "drawers", "id", VECTOR_UPPER, "tombstonedAt", TypedValue::Timestamp(NOW));
    }
    h
}

/// The CAS, reject and settle gates decide by the caller's exact copy. When that copy fails its content
/// or liveness guard, the lowercase copy that would pass is not written.
#[test]
fn guard_failure_does_not_select_another_uuid_copy() {
    let mut checks = Checks::default();
    let marks: [(&str, fn(&Lookup) -> bool); 3] = [
        ("CAS", |h| h.store.set_facts_extracted_if_content_matches(VECTOR_UPPER, EXTRACTED, NOW).ok() == Some(0)),
        ("reject", |h| h.store.mark_fact_extraction_rejected(VECTOR_UPPER, EXTRACTED, RECIPE, NOW).ok() == Some(None)),
        ("settle", |h| h.store.mark_fact_extraction_settled(VECTOR_UPPER, EXTRACTED, RECIPE, NOW).ok() == Some(None)),
    ];
    for backend in BACKENDS {
        for tombstoned in [false, true] {
            let leg = format!("{backend:?}, {}", if tombstoned { "tombstoned caller" } else { "stale caller" });
            for (name, mark) in marks {
                let h = guard_pair(backend, tombstoned);
                let before = operational(&h, VECTOR_LOWER);
                checks.check(mark(&h), format!("{leg} {name}: the exact caller copy refuses and writes no row"));
                checks.check(operational(&h, VECTOR_LOWER) == before,
                             format!("{leg} {name}: the lowercase copy's bitmap is unchanged"));
            }
        }
    }
    checks.finish("guard_failure_does_not_select_another_uuid_copy");
}

/// Publication decides by the caller's exact copy. When that copy fails its content or liveness guard,
/// no fact is filed, no source flag is set and the derivation acceptance callback is not invoked.
#[test]
fn publication_guard_does_not_select_another_uuid_copy() {
    let mut checks = Checks::default();
    for backend in BACKENDS {
        for tombstoned in [false, true] {
            let leg = format!("{backend:?}, {}", if tombstoned { "tombstoned caller" } else { "stale caller" });

            let h = guard_pair(backend, tombstoned);
            let before = operational(&h, VECTOR_LOWER);
            let published = h.store.publish_extracted_facts(
                VECTOR_UPPER, EXTRACTED, RECIPE, &[claim(PUBLISHED_FACT, VECTOR_UPPER)], NOW);
            checks.check(published.ok() == Some(None), format!("{leg} publish: the exact caller copy refuses"));
            checks.check(rows(&h, "kg_facts", "id", &[PUBLISHED_FACT]).is_empty(),
                         format!("{leg} publish: no fact is filed"));
            checks.check(operational(&h, VECTOR_LOWER) == before,
                         format!("{leg} publish: the lowercase copy's bitmap is unchanged"));

            let h = guard_pair(backend, tombstoned);
            let before = operational(&h, VECTOR_LOWER);
            let mut acceptance_calls = 0usize;
            let mut accept = |_: &dyn RowStore, _: &FactDerivationSourceGuard|
                -> Result<FactDerivationPublicationDecision, LocusKitError> {
                acceptance_calls += 1;
                Ok(FactDerivationPublicationDecision::Publish)
            };
            let context = FactDerivationPublicationContext::new("result-1", "work-1", "revision-1", 0);
            let published = h.store.publish_extracted_facts_with_derivation(
                VECTOR_UPPER, EXTRACTED, RECIPE, &[claim(PUBLISHED_FACT, VECTOR_UPPER)], NOW, &context, &mut accept);
            checks.check(published.ok() == Some(None), format!("{leg} derivation: the exact caller copy refuses"));
            checks.check(acceptance_calls == 0, format!("{leg} derivation: the acceptance callback is not invoked"));
            checks.check(rows(&h, "kg_facts", "id", &[PUBLISHED_FACT]).is_empty(),
                         format!("{leg} derivation: no fact is filed"));
            checks.check(operational(&h, VECTOR_LOWER) == before,
                         format!("{leg} derivation: the lowercase copy's bitmap is unchanged"));
        }
    }
    checks.finish("publication_guard_does_not_select_another_uuid_copy");
}
