// codechi:test zit
//! Provisions that do not finish: an old backing is refused, and a wiring
//! failure keeps the admitted stamps and closes the estate.

use std::sync::Arc;

use genius_locus_kit::coordinator::{EstateKind, GeniusLocusKitError};
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateBackingStorage, EstateCoordinator};

use super::super::support::{new_sqlite_backing, stamp_format, stamp_of};
use super::{assert_wiring_failure, models, owner, params, source};
use crate::scratch::ScratchDir;

/// A historical backing is refused by provisioning's creation-only check
/// (S-234 R-3: a distinct backing must be new or stamped current), before any
/// stamp or wiring, and is not upgraded. The refused source gets no stamp
/// either.
#[test]
fn glk_provision_refuses_an_old_backing_stamp_and_does_not_upgrade_it() {
    let scratch = ScratchDir::new("format-provision-old");
    let (new_backing, backing) = new_sqlite_backing(scratch.path());
    let (first_token, first_store, first_storage) = source();
    let mut coord = EstateCoordinator::new();
    let first = coord
        .provision(
            first_token,
            first_store,
            first_storage,
            Some(new_backing),
            owner(),
            params(EstateKind::Glk),
            models(),
        )
        .expect("first provision builds the backing");
    coord.close(&first).expect("close the first estate");
    stamp_format(&backing, EstateFormatVersion::V1_17);

    let (second_token, second_store, second_storage) = source();
    let outcome = coord
        .provision(
            second_token,
            second_store,
            Arc::clone(&second_storage),
            Some(EstateBackingStorage { storage: Arc::clone(&backing), new_database: None }),
            owner(),
            params(EstateKind::Glk),
            models(),
        )
        .map(|_| ());
    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => {
            assert_eq!(reason, "backing database is neither new nor current: stamped 1.17");
        }
        other => panic!("an old backing must be refused, got {other:?}"),
    }
    assert_eq!(
        stamp_of(&backing),
        Some(EstateFormatVersion::V1_17),
        "provisioning must not upgrade a historical backing"
    );
    assert_eq!(stamp_of(&second_storage), None, "a refused provision stamps no source");
    assert_eq!(coord.open_estate_count(), 0, "a refused provision leaves no open estate");
}

/// Fresh Glk formats are stamped before wiring fails at engine open.
/// The stamps must be retained, and the estate closed.
#[test]
fn glk_failed_wiring_keeps_admitted_formats_and_closes_the_estate() {
    let scratch = ScratchDir::new("format-provision-fail-glk");
    let (new_backing, backing) = new_sqlite_backing(scratch.path());
    let (new_database, store, storage) = source();
    let mut coord = EstateCoordinator::new();
    let outcome = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            Some(new_backing),
            owner(),
            params(EstateKind::Glk),
            Vec::new(),
        )
        .map(|_| ());
    assert_wiring_failure(outcome);
    assert_eq!(coord.open_estate_count(), 0, "a wiring failure closes the estate");
    assert_eq!(
        stamp_of(&storage),
        Some(EstateFormatVersion::CURRENT),
        "the source format admitted before wiring is kept when wiring fails"
    );
    assert_eq!(
        stamp_of(&backing),
        Some(EstateFormatVersion::CURRENT),
        "the backing format admitted before wiring is kept when wiring fails"
    );
}

/// CorpusOnly retains its stamp on one storage and closes the estate when wiring fails.
#[test]
fn corpus_only_failed_wiring_keeps_admitted_format_and_closes_the_estate() {
    let (new_database, store, storage) = source();
    let mut coord = EstateCoordinator::new();
    let outcome = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            None,
            owner(),
            params(EstateKind::CorpusOnly),
            Vec::new(),
        )
        .map(|_| ());
    assert_wiring_failure(outcome);
    assert_eq!(coord.open_estate_count(), 0, "a wiring failure closes the estate");
    assert_eq!(
        stamp_of(&storage),
        Some(EstateFormatVersion::CURRENT),
        "the format admitted before wiring is kept when wiring fails"
    );
}
