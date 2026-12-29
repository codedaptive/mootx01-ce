// codechi:test zit
//! A failing source is returned as an error, never read as absent.

use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_acceptance_source::{FactDerivationAcceptancePointer, FactDerivationAcceptanceSource};
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;

use super::support::{NOW, bare_storage, acceptance_schema, bound_estate, Binding, bound_fact, write_pointer_row, install};

/// Fails both questions with a backend error.
struct FailingSource;

impl FactDerivationAcceptanceSource for FailingSource {
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("acceptance source unreachable".into()))
    }

    fn acceptance_pointer(&self, _work_key_digest: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("acceptance source unreachable".into()))
    }
}

/// A failing source is the answer: the probe and the reads return its error,
/// never "no protocol", an empty list or a hidden fact.
#[test]
fn a_failing_seam_is_thrown_never_read_as_absent() {
    let branch_three_only = bare_storage();
    assert!(FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(
        branch_three_only.as_ref(), Some(&FailingSource)).is_err(), "the probe returns the source's error");

    let (store, estate, storage) = bound_estate("r305-failing");
    storage.open(&acceptance_schema()).expect("acceptance fixture schema");
    let fact = bound_fact(&*store, &estate, storage.as_ref(), "failing", NOW);
    write_pointer_row(storage.as_ref(), &Binding::of("failing").work_key, &Binding::of("failing").accepting_pointer());
    install(&estate, Arc::new(FailingSource));

    assert!(FactDerivationBindingStore::filter_accepted_fact_derivations(storage.as_ref(), &*store, vec![fact]).is_err(),
        "the filter returns the source's error");
    assert!(store.count_status_kg_facts().is_err(), "count_status_kg_facts returns the source's error");
}
