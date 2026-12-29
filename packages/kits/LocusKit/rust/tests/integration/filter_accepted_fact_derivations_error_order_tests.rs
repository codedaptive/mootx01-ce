use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_acceptance_source::FactDerivationAcceptanceSource;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use persistence_kit::TypedValue;
use super::bound_fact_support::{bound_fact, NOW};
use super::filter_accepted_fact_derivations_fakes::ErrorOrderSource;
use super::filter_accepted_fact_derivations_fixture::{Fixture, oracle};

macro_rules! error_order_case {
    ($name:ident, $with_source:expr, $corrupt_first:expr, $second:expr, $failing:expr, $expected:expr) => {
        #[test]
        fn $name() {
            let fixture = Fixture::new();
            let first = bound_fact(&*fixture.store, &fixture.estate, fixture.storage.as_ref(), "first", NOW + 10);
            let mut facts = vec![first];
            if $second {
                facts.push(bound_fact(&*fixture.store, &fixture.estate, fixture.storage.as_ref(), "second", NOW + 20));
            }
            let corrupt = if $corrupt_first { 0 } else { 1 };
            fixture.set("drawers", &facts[corrupt].source_drawer_id, "lineageID", TypedValue::Text("not-a-uuid".into()));
            let source = Arc::new(ErrorOrderSource { failing_work: $failing });
            if $with_source {
                assert!(fixture.store.install_fact_derivation_acceptance_source(Some(source.clone())));
            }
            let source_ref = if $with_source { Some(source.as_ref() as &dyn FactDerivationAcceptanceSource) } else { None };
            let oracle_error = oracle(fixture.storage.as_ref(), &*fixture.store, source_ref, facts.clone()).unwrap_err();
            let actual = FactDerivationBindingStore::filter_accepted_fact_derivations(fixture.storage.as_ref(), &*fixture.store, facts).unwrap_err();
            assert_eq!(actual, $expected);
            assert_eq!(actual, oracle_error);
        }
    };
}

error_order_case!(source_error_before_corrupt_drawer, true, false, true, Some("work-first"),
    LocusKitError::DatabaseUnavailable("acceptance failed for work-first".into()));
error_order_case!(corrupt_drawer_before_source_error, true, true, true, Some("work-second"),
    LocusKitError::CorruptStoredValue { table: "drawers".into(), column: "lineageID".into(), stored_text: "not-a-uuid".into() });
error_order_case!(accepted_source_before_corrupt_drawer, true, false, true, Some("work-second"),
    LocusKitError::CorruptStoredValue { table: "drawers".into(), column: "lineageID".into(), stored_text: "not-a-uuid".into() });
error_order_case!(corrupt_drawer_without_source, false, true, false, None,
    LocusKitError::CorruptStoredValue { table: "drawers".into(), column: "lineageID".into(), stored_text: "not-a-uuid".into() });
