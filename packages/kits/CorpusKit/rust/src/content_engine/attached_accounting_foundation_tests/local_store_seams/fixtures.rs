// fixtures.rs: index-state fixtures, a tapped local estate and the caller-block runner.

use crate::error::CorpusKitResult;
use crate::index_state_operational::{
    FEED_CURSOR_BITMAP, INDEX_BIT_HAS_DENSE_TEXT, INDEX_BIT_LEXICALLY_INDEXED, INDEX_BIT_REMOVED,
    INDEX_BIT_SHARED_ROWS_RETAINED,
};
use crate::index_state_store::{CorpusIndexState, CorpusIndexStateStore};
use crate::provider_configuration_store::CorpusProviderConfigurationStore;
use crate::provider_coverage_store::CorpusProviderCoverageStore;
use persistence_kit::{RowStore, Storage};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use super::super::storage_fixtures::{in_transaction, plain_storage};
use super::super::test_constants::NOW_MILLIS;
use super::tap::Tap;
use super::tap_storage::TapStorage;
use super::test_constants::{COVERED_SLOT_ZERO, SENTINEL};

/// A checkpoint for `content_id` with revision 3, digest `digest-<id>`, index version 2,
/// no cursor, `NOW_MILLIS`, and the named bitmap.
pub(super) fn ix_state(content_id: &str, bitmap: i64) -> CorpusIndexState {
    CorpusIndexState {
        content_id: content_id.to_string(),
        revision: 3,
        digest: format!("digest-{content_id}"),
        index_version: 2,
        applied_cursor: None,
        updated_at_millis: NOW_MILLIS,
        operational_bitmap: bitmap,
    }
}

/// Seven checkpoints, one per lifecycle the active, removed and retained filters tell
/// apart, plus a stray bit 16 without the removed bit. The feed-cursor sentinel carries
/// the zero bitmap and is never active.
pub(super) fn index_fixtures() -> Vec<CorpusIndexState> {
    vec![
        ix_state("active-a", INDEX_BIT_LEXICALLY_INDEXED),
        ix_state(
            "active-b",
            INDEX_BIT_LEXICALLY_INDEXED | INDEX_BIT_HAS_DENSE_TEXT | COVERED_SLOT_ZERO,
        ),
        ix_state("pending-c", 0),
        ix_state("removed-d", INDEX_BIT_REMOVED),
        ix_state("removed-lexical-f", INDEX_BIT_REMOVED | INDEX_BIT_LEXICALLY_INDEXED),
        ix_state("retained-e", INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED),
        ix_state("stray-16", INDEX_BIT_SHARED_ROWS_RETAINED),
        ix_state(SENTINEL, FEED_CURSOR_BITMAP),
    ]
}

/// The fixture from `index_fixtures` named `content_id`; panics when there is none.
pub(super) fn fixture(content_id: &str) -> CorpusIndexState {
    index_fixtures()
        .into_iter()
        .find(|state| state.content_id == content_id)
        .expect("named fixture exists")
}

/// Owned copies of `values`, in order.
pub(super) fn ids(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// The set of owned copies of `values`.
pub(super) fn id_set(values: &[&str]) -> HashSet<String> {
    values.iter().map(|value| value.to_string()).collect()
}

/// A map from each pair's first string to its second.
pub(super) fn string_map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

/// One coverage entry: content ID, model ID and basis digest.
pub(super) fn coverage_row(content_id: &str, model_id: &str, digest: &str) -> (String, String, String) {
    (content_id.to_string(), model_id.to_string(), digest.to_string())
}

/// The bitmap of `content_id`'s checkpoint read through `rows`, or `None` when absent.
pub(super) fn bitmap_from(
    index: &CorpusIndexStateStore,
    content_id: &str,
    rows: &Arc<dyn RowStore>,
) -> CorpusKitResult<Option<i64>> {
    Ok(index.state_from(content_id, rows)?.map(|state| state.operational_bitmap))
}

/// A tapped estate with the configuration, coverage and index-state declarations
/// migrated and `states` committed through the public checkpoint write. The tap's
/// event log starts empty.
pub(super) fn local_estate(states: &[CorpusIndexState]) -> (Arc<dyn Storage>, Arc<Tap>) {
    let inner = plain_storage();
    inner
        .migrate(&CorpusProviderConfigurationStore::schema_declaration())
        .expect("migrate configuration");
    inner
        .migrate(&CorpusProviderCoverageStore::schema_declaration())
        .expect("migrate coverage");
    inner
        .migrate(&CorpusIndexStateStore::schema_declaration())
        .expect("migrate index state");
    let tap = Arc::new(Tap::default());
    let storage: Arc<dyn Storage> =
        Arc::new(TapStorage { inner, tap: Arc::clone(&tap) });
    let index = CorpusIndexStateStore::new(Arc::clone(&storage));
    for state in states {
        index.advance(state).expect("commit fixture state");
    }
    tap.clear_events();
    (storage, tap)
}

/// Runs `body` in one caller transaction while the store's own handle refuses every
/// operation (Swift `outerHandleRefuses`), and checks the helpers opened no transaction
/// of their own.
pub(super) fn in_caller_block<T>(
    storage: &Arc<dyn Storage>,
    tap: &Tap,
    body: impl FnOnce(&Arc<dyn RowStore>) -> T,
) -> T {
    let opened = tap.transactions();
    tap.refuse_outer(true);
    let out = in_transaction(storage, body);
    tap.refuse_outer(false);
    assert_eq!(
        tap.transactions() - opened,
        1,
        "the caller-row helpers open no transaction of their own"
    );
    out
}
