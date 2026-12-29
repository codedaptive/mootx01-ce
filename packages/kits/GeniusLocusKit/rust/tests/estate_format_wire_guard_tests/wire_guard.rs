// codechi:test rit
// ---------------------------------------------------------------------------
// 2. The wiring guard: refusal before any write
// Past 150 lines: the wiring-guard harness (`wire`, `wired_estate`, `refuses_before_any_write` and
// their helpers, about 160 lines) serves only these 29 tests.
// ---------------------------------------------------------------------------

use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit::coordinator::{EstateKind, GeniusLocusKitError};
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::Storage;

use super::support::{apply_stamp, sqlite_backing, stamp_format, Stamp, DB, NOW, OWNER};
use crate::estate_format_write_log::{disk_state, CountingStorage, DiskState, WriteLog};
use crate::scratch::ScratchDir;

/// The public wiring entry points that reach the admission seam.
#[derive(Clone, Copy, Debug)]
enum Entry {
    /// `wire_substores` with `EstateKind::Glk`.
    SubstoresGlk,
    /// `wire_substores` with `EstateKind::CorpusOnly`.
    SubstoresCorpusOnly,
    /// `wire_glk_substores`.
    GlkWritable,
    /// `wire_glk_substores_readonly`.
    GlkReadonly,
}

impl Entry {
    fn kind(self) -> EstateKind {
        match self {
            Entry::SubstoresCorpusOnly => EstateKind::CorpusOnly,
            _ => EstateKind::Glk,
        }
    }

    fn wire(
        self,
        coord: &mut EstateCoordinator,
        handle: &EstateHandle,
        backing: Arc<dyn Storage>,
    ) -> Result<(), GeniusLocusKitError> {
        match self {
            Entry::SubstoresGlk | Entry::SubstoresCorpusOnly => {
                coord.wire_substores(handle, self.kind(), backing, default_ensemble(), NOW)
            }
            Entry::GlkWritable => coord.wire_glk_substores(handle, backing, default_ensemble(), NOW),
            Entry::GlkReadonly => {
                coord.wire_glk_substores_readonly(handle, backing, default_ensemble(), NOW)
            }
        }
    }
}

/// An open estate whose backing holds a valid layout, written by the writable
/// wire path under a CURRENT stamp. The handle is closed and reopened, so the
/// reopened handle is open and not yet wired.
struct WiredEstate {
    coord: EstateCoordinator,
    handle: EstateHandle,
    backing: Arc<dyn Storage>,
    /// Declared last, so the estate is dropped before directory teardown.
    scratch: ScratchDir,
}

fn wired_estate(kind: EstateKind) -> WiredEstate {
    let scratch = ScratchDir::new("format-wire");
    let backing = sqlite_backing(scratch.path());
    // The stamp is CURRENT before the layout is built, so the layout is the one
    // a current estate carries. A tamper then changes only the stamp.
    stamp_format(&backing, EstateFormatVersion::CURRENT);
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("in-memory drawer store"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new(OWNER), 0, i64::MAX)
        .expect("open the estate");
    let built = match kind {
        EstateKind::CorpusOnly => {
            coord.wire_substores(&handle, EstateKind::CorpusOnly, Arc::clone(&backing), default_ensemble(), NOW)
        }
        _ => coord.wire_glk_substores(&handle, Arc::clone(&backing), default_ensemble(), NOW),
    };
    built.expect("the writable wire builds the layout under a current stamp");
    coord.close(&handle).expect("close the built estate");
    let handle = coord
        .open(store, OwnerCredentials::new(OWNER), 0, i64::MAX)
        .expect("reopen the estate unwired");
    WiredEstate { coord, handle, backing, scratch }
}

/// Assert the refusal contract. The outer error is the existing
/// `UnderlyingEstateFailure`, with the format error's Display text as its reason.
/// The backing saw no write attempt, the files are byte-identical, and no
/// Corpus or VectorStore was registered.
#[allow(clippy::too_many_arguments)]
fn assert_wire_refused(
    label: &str,
    result: Result<(), GeniusLocusKitError>,
    stamp: Stamp,
    log: &WriteLog,
    before: &DiskState,
    after: &DiskState,
    coord: &EstateCoordinator,
    handle: &EstateHandle,
) {
    let attempts = log.attempts();
    let reason = match result {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => reason,
        other => panic!(
            "{label}: expected a refusal as UnderlyingEstateFailure, got {other:?}; \
             backing write attempts before the call returned: {attempts:?}"
        ),
    };
    assert_eq!(
        reason,
        match stamp {
            Stamp::Historical1_17 => "estate format 1.17 requires migration to 1.19; run mootx01 upgrade with the estate stopped",
            Stamp::Historical1_10 => "estate format 1.10 requires migration to 1.19; run mootx01 upgrade with the estate stopped",
            Stamp::Future9_9 => "estate format 9.9 is not directly supported by GLK 1.19",
            Stamp::Unstamped => "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped",
            Stamp::MissingSingleton => "estate format storage failure: registered singleton row is missing",
            Stamp::Malformed => "estate format storage failure: registered singleton major is malformed",
            Stamp::Current => panic!("{label}: this case is admitted, not refused"),
        },
        "{label}: the refusal reason must be the format error's Display text"
    );
    assert!(
        attempts.is_empty(),
        "{label}: the refusal must precede every write; the backing saw {attempts:?}"
    );
    assert_eq!(before, after, "{label}: the refusal must leave the estate files byte-identical");
    assert!(!coord.has_corpus(handle), "{label}: the refusal must not register a Corpus");
    assert!(!coord.has_vector_store(handle), "{label}: the refusal must not register a VectorStore");
}

fn refuses_before_any_write(entry: Entry, stamp: Stamp) {
    let mut estate = wired_estate(entry.kind());
    apply_stamp(&estate.backing, stamp);
    let before = disk_state(estate.scratch.path(), DB);
    let (counted, log) = CountingStorage::wrap(Arc::clone(&estate.backing));
    let result = entry.wire(&mut estate.coord, &estate.handle, counted);
    let after = disk_state(estate.scratch.path(), DB);
    assert_wire_refused(
        &format!("{entry:?} with {stamp:?}"),
        result,
        stamp,
        &log,
        &before,
        &after,
        &estate.coord,
        &estate.handle,
    );
}

macro_rules! refusal_test {
    ($name:ident, $entry:ident, $stamp:ident) => {
        #[test]
        fn $name() {
            refuses_before_any_write(Entry::$entry, Stamp::$stamp);
        }
    };
}

refusal_test!(wire_substores_glk_refuses_1_17_before_any_write, SubstoresGlk, Historical1_17);
refusal_test!(wire_substores_glk_refuses_1_10_before_any_write, SubstoresGlk, Historical1_10);
refusal_test!(wire_substores_glk_refuses_future_9_9_before_any_write, SubstoresGlk, Future9_9);
refusal_test!(wire_substores_glk_refuses_missing_stamp_before_any_write, SubstoresGlk, Unstamped);
refusal_test!(wire_substores_glk_refuses_missing_singleton_before_any_write, SubstoresGlk, MissingSingleton);
refusal_test!(wire_substores_glk_refuses_malformed_singleton_before_any_write, SubstoresGlk, Malformed);

refusal_test!(wire_substores_corpus_only_refuses_1_17_before_any_write, SubstoresCorpusOnly, Historical1_17);
refusal_test!(wire_substores_corpus_only_refuses_1_10_before_any_write, SubstoresCorpusOnly, Historical1_10);
refusal_test!(wire_substores_corpus_only_refuses_future_9_9_before_any_write, SubstoresCorpusOnly, Future9_9);
refusal_test!(wire_substores_corpus_only_refuses_missing_stamp_before_any_write, SubstoresCorpusOnly, Unstamped);
refusal_test!(wire_substores_corpus_only_refuses_missing_singleton_before_any_write, SubstoresCorpusOnly, MissingSingleton);
refusal_test!(wire_substores_corpus_only_refuses_malformed_singleton_before_any_write, SubstoresCorpusOnly, Malformed);

refusal_test!(wire_glk_substores_refuses_1_17_before_any_write, GlkWritable, Historical1_17);
refusal_test!(wire_glk_substores_refuses_1_10_before_any_write, GlkWritable, Historical1_10);
refusal_test!(wire_glk_substores_refuses_future_9_9_before_any_write, GlkWritable, Future9_9);
refusal_test!(wire_glk_substores_refuses_missing_stamp_before_any_write, GlkWritable, Unstamped);
refusal_test!(wire_glk_substores_refuses_missing_singleton_before_any_write, GlkWritable, MissingSingleton);
refusal_test!(wire_glk_substores_refuses_malformed_singleton_before_any_write, GlkWritable, Malformed);

refusal_test!(wire_glk_substores_readonly_refuses_1_17_before_any_write, GlkReadonly, Historical1_17);
refusal_test!(wire_glk_substores_readonly_refuses_1_10_before_any_write, GlkReadonly, Historical1_10);
refusal_test!(wire_glk_substores_readonly_refuses_future_9_9_before_any_write, GlkReadonly, Future9_9);
refusal_test!(wire_glk_substores_readonly_refuses_missing_stamp_before_any_write, GlkReadonly, Unstamped);
refusal_test!(wire_glk_substores_readonly_refuses_missing_singleton_before_any_write, GlkReadonly, MissingSingleton);
refusal_test!(wire_glk_substores_readonly_refuses_malformed_singleton_before_any_write, GlkReadonly, Malformed);

// Positive controls. A CURRENT stamp is admitted through every entry, and
// LocusOnly bypasses the format check.

fn admits_current(entry: Entry) {
    let mut estate = wired_estate(entry.kind());
    let (counted, _log) = CountingStorage::wrap(Arc::clone(&estate.backing));
    entry
        .wire(&mut estate.coord, &estate.handle, counted)
        .unwrap_or_else(|error| panic!("{entry:?}: a CURRENT stamp must be admitted, got {error:?}"));
    assert!(
        estate.coord.has_corpus(&estate.handle),
        "{entry:?}: an admitted wire registers the Corpus"
    );
}

#[test]
fn wire_substores_glk_admits_current() {
    admits_current(Entry::SubstoresGlk);
}

#[test]
fn wire_substores_corpus_only_admits_current() {
    admits_current(Entry::SubstoresCorpusOnly);
}

#[test]
fn wire_glk_substores_admits_current() {
    admits_current(Entry::GlkWritable);
}

#[test]
fn wire_glk_substores_readonly_admits_current() {
    admits_current(Entry::GlkReadonly);
}

/// LocusOnly wires no sub-store and never reads the format. A historical stamp
/// on its backing is not refused, and nothing is written.
#[test]
fn wire_substores_locus_only_bypasses_the_format_check() {
    let mut estate = wired_estate(EstateKind::Glk);
    apply_stamp(&estate.backing, Stamp::Historical1_17);
    let before = disk_state(estate.scratch.path(), DB);
    let (counted, log) = CountingStorage::wrap(Arc::clone(&estate.backing));
    estate
        .coord
        .wire_substores(&estate.handle, EstateKind::LocusOnly, counted, default_ensemble(), NOW)
        .expect("LocusOnly wires nothing and is not format-checked");
    let after = disk_state(estate.scratch.path(), DB);
    assert!(log.attempts().is_empty(), "LocusOnly wrote: {:?}", log.attempts());
    assert_eq!(before, after, "LocusOnly must leave the estate files untouched");
    assert!(!estate.coord.has_corpus(&estate.handle), "LocusOnly registers no Corpus");
}
