// codechi:test rit
// warm_test.rs: tests for eidetic_lib::warm, the call that loads
// lattice_lib's FDC artifacts (and with them the word-class table) ahead
// of the first lookup.
//
// No timing assertions: the FDC bundle is process-wide, so whichever test
// first touches FDC pays the load, and a test cannot tell whether warm or
// an earlier Fdc::is_available call did it.

use eidetic_lib::{lookup_no_record_with_kind, warm};
use lattice_lib::{table_version, Fdc, FdcContentKind};

/// After warm returns, the FDC engine reports itself ready.
// slow: end-to-end product validation (FDC build)
#[test]
fn warm_makes_fdc_available() {
    let _guard = crate::serial::global_lock();
    warm();
    assert!(Fdc::is_available());
}

/// Calling warm repeatedly is safe and leaves the engine ready and on the
/// same data version.
// slow: end-to-end product validation (FDC build)
#[test]
fn warm_is_idempotent() {
    let _guard = crate::serial::global_lock();
    warm();
    let first_version = Fdc::data_version().to_string();
    warm();
    warm();
    assert!(Fdc::is_available());
    assert_eq!(Fdc::data_version(), first_version);
}

/// warm changes no lookup answer: the anchor for a term is the same whether
/// it is computed before or after warm.
// slow: end-to-end product validation (FDC build)
#[test]
fn lookup_after_warm_matches_lookup_without_warm() {
    let _guard = crate::serial::global_lock();
    let terms = ["photosynthesis in plants", "", "!!!???"];
    let before: Vec<_> = terms.iter().map(|t| lookup_no_record_with_kind(t, FdcContentKind::Text)).collect();
    warm();
    let after: Vec<_> = terms.iter().map(|t| lookup_no_record_with_kind(t, FdcContentKind::Text)).collect();
    assert_eq!(before, after);
}

/// warm loads the word-class table without publishing a new one: the table's
/// live-swap version is the same before and after. A warm-up that swapped or
/// reloaded the table would bump it.
// slow: end-to-end product validation (FDC build)
#[test]
fn warm_leaves_word_class_table_version_unchanged() {
    let _guard = crate::serial::global_lock();
    let before = table_version();
    warm();
    warm();
    assert_eq!(table_version(), before);
}
