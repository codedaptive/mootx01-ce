// expectations.rs: assertions on the error kind a result carries.

use crate::error::{CorpusKitError, CorpusKitResult};

pub(super) fn expect_decoding<T>(result: CorpusKitResult<T>, why: &str) {
    assert!(
        matches!(result.err(), Some(CorpusKitError::DecodingFailure(_))),
        "{why}: expected DecodingFailure"
    );
}

pub(super) fn expect_guard<T>(result: CorpusKitResult<T>, why: &str) {
    assert_eq!(
        result.err(),
        Some(CorpusKitError::IngestAccountingMaintenanceRequired),
        "{why}: expected the maintenance guard"
    );
}

pub(super) fn expect_store_io<T>(result: CorpusKitResult<T>, why: &str) {
    assert!(
        matches!(result.err(), Some(CorpusKitError::StoreUnavailable(_))),
        "{why}: expected StoreUnavailable"
    );
}
