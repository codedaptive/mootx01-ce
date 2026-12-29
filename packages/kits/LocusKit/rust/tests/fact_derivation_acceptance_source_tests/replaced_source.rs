// codechi:test zit
//! A filter or status count reads the installed source once per operation.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_acceptance_source::{FactDerivationAcceptancePointer, FactDerivationAcceptanceSource};
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;

use super::support::{NOW, bound_estate, Binding, bound_fact, ids, install};

/// Counts every question it is asked and answers no protocol and no pointer.
struct CountingSource {
    calls: AtomicUsize,
}

impl CountingSource {
    /// The number of questions asked so far.
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl FactDerivationAcceptanceSource for CountingSource {
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(false)
    }

    fn acceptance_pointer(&self, _work_key_digest: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(None)
    }
}

/// Answers pointers from a fixed map like `PointerSource` and, on the first
/// pointer question after `arm`, installs its armed replacement on `store`.
struct ReplacingSource {
    pointers: BTreeMap<String, FactDerivationAcceptancePointer>,
    store: Weak<InMemoryDrawerStore>,
    replacement: Mutex<Option<Arc<dyn FactDerivationAcceptanceSource>>>,
}

impl ReplacingSource {
    /// Arms `replacement` to be installed on the next pointer question.
    fn arm(&self, replacement: Arc<dyn FactDerivationAcceptanceSource>) {
        *self.replacement.lock().unwrap() = Some(replacement);
    }
}

impl FactDerivationAcceptanceSource for ReplacingSource {
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError> {
        Ok(true)
    }

    fn acceptance_pointer(&self, work_key_digest: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError> {
        let armed = self.replacement.lock().unwrap().take();
        if let (Some(replacement), Some(store)) = (armed, self.store.upgrade()) {
            store.install_fact_derivation_acceptance_source(Some(replacement));
        }
        Ok(self.pointers.get(work_key_digest).cloned())
    }
}

/// A filter or a status count reads the installed source once and uses that copy
/// throughout: a source replaced during the operation does not change its answer.
#[test]
fn a_source_replaced_mid_operation_does_not_change_its_answer() {
    let (store, estate, storage) = bound_estate("r305-replaced");
    let first = bound_fact(&*store, &estate, storage.as_ref(), "replaced-first", NOW);
    let second = bound_fact(&*store, &estate, storage.as_ref(), "replaced-second", NOW + 1);
    let pointers = ["replaced-first", "replaced-second"]
        .map(|label| (Binding::of(label).work_key, Binding::of(label).accepting_pointer()));
    let source_a = Arc::new(ReplacingSource {
        pointers: BTreeMap::from(pointers),
        store: Arc::downgrade(&store),
        replacement: Mutex::new(None),
    });
    let source_b = Arc::new(CountingSource { calls: AtomicUsize::new(0) });
    let expected = BTreeSet::from([first.id.clone(), second.id.clone()]);

    source_a.arm(source_b.clone());
    install(&estate, source_a.clone());
    let filtered = FactDerivationBindingStore::filter_accepted_fact_derivations(storage.as_ref(), &*store,
        vec![first, second]).expect("filter");
    assert_eq!(ids(&filtered), expected, "filter: both facts visible through the first source");
    assert_eq!(source_b.calls(), 0, "filter: the replacement was never asked");
    let installed = store.fact_derivation_acceptance_source().expect("filter: a source is installed");
    installed.acceptance_pointer("probe").expect("probe");
    assert_eq!(source_b.calls(), 1, "filter: the replacement was installed mid-operation");

    source_a.arm(source_b.clone());
    install(&estate, source_a.clone());
    assert_eq!(store.count_status_kg_facts().expect("count_status_kg_facts").active, 2,
        "count: both facts counted through the first source");
    assert_eq!(source_b.calls(), 1, "count: the replacement was never asked");
    let installed = store.fact_derivation_acceptance_source().expect("count: a source is installed");
    installed.acceptance_pointer("probe").expect("probe");
    assert_eq!(source_b.calls(), 2, "count: the replacement was installed mid-operation");
}
