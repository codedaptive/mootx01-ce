// codechi:test zit
//! Installing reports whether a source is installed, and `None` clears it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::support::{NOW, PointerSource, acceptance_schema, bound_estate, Binding, bound_fact, write_pointer_row, ids, install};

/// Installing reports whether a source is now installed; `None` clears it and
/// subsequent filters read `derivation_acceptance` directly when needed.
#[test]
fn install_reports_and_clears() {
    let (store, estate, storage) = bound_estate("r305-install");
    storage.open(&acceptance_schema()).expect("acceptance fixture schema");
    let fact = bound_fact(&*store, &estate, storage.as_ref(), "install", NOW);
    write_pointer_row(storage.as_ref(), &Binding::of("install").work_key, &Binding::of("install").accepting_pointer());

    assert!(!estate.has_fact_derivation_acceptance_source(), "no source before an install");
    install(&estate, Arc::new(PointerSource { pointers: BTreeMap::new() }));
    assert!(estate.has_fact_derivation_acceptance_source(), "has after install");
    assert!(estate.all_kg_facts().expect("all_kg_facts").is_empty(), "the installed source has no pointer: hidden");

    assert!(!estate.install_fact_derivation_acceptance_source(None), "install None reports none installed");
    assert!(!estate.has_fact_derivation_acceptance_source(), "has after clear");
    assert_eq!(ids(&estate.all_kg_facts().expect("all_kg_facts")), BTreeSet::from([fact.id]),
        "the table pointer is read again");
}
