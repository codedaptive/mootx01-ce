// codechi:test zut
use persistence_kit::StorageErrorClass;
use vault_kit::VaultKitError;

use super::json_import_lower_error::json_import_lower_error;
use crate::v2::data_mobility::{V2JsonImportLowerError, V2StorageRefusal};

#[test]
fn json_import_lower_error_reads_the_storage_class_not_the_text() {
    let storage_failure = |class, reason: &str| VaultKitError::StorageFailure {
        verb: "jsonImport".to_owned(), class, reason: reason.to_owned(),
    };
    let busy = |cause: &str| V2JsonImportLowerError::Storage {
        refusal: V2StorageRefusal {
            code: "storage_busy", message: "The estate's storage is busy.".to_owned(), retryable: true,
        },
        cause: cause.to_owned(),
    };
    let mut failures = Vec::new();
    for (row, failure, expected) in [
        (
            "invalid seed",
            VaultKitError::SeedFileInvalid("bad seed at record 4".to_owned()),
            V2JsonImportLowerError::InvalidSeed("bad seed at record 4".to_owned()),
        ),
        (
            "transaction conflict",
            storage_failure(StorageErrorClass::TransactionConflict, "backend unavailable"),
            busy("VaultKit storage failure: verb 'jsonImport' failed (TransactionConflict): backend unavailable"),
        ),
        (
            "pool exhausted",
            storage_failure(StorageErrorClass::PoolExhausted, "no connection"),
            busy("VaultKit storage failure: verb 'jsonImport' failed (PoolExhausted): no connection"),
        ),
        (
            "backend unavailable",
            storage_failure(StorageErrorClass::BackendUnavailable, "transaction conflict"),
            V2JsonImportLowerError::Storage {
                refusal: V2StorageRefusal {
                    code: "storage_unavailable",
                    message: "The estate's storage is unavailable.".to_owned(),
                    retryable: false,
                },
                cause: "VaultKit storage failure: verb 'jsonImport' failed (BackendUnavailable): transaction conflict".to_owned(),
            },
        ),
        (
            "row not found",
            storage_failure(StorageErrorClass::RowNotFound, "pool exhausted"),
            V2JsonImportLowerError::Unavailable(
                "VaultKit storage failure: verb 'jsonImport' failed (RowNotFound): pool exhausted".to_owned(),
            ),
        ),
        (
            "verb error names a storage class",
            VaultKitError::VerbError("TransactionConflict".to_owned()),
            V2JsonImportLowerError::Unavailable("VaultKit verb error: TransactionConflict".to_owned()),
        ),
        (
            "adapter error names a storage class",
            VaultKitError::AdapterError("BackendUnavailable".to_owned()),
            V2JsonImportLowerError::Unavailable("VaultKit adapter error: BackendUnavailable".to_owned()),
        ),
    ] {
        let actual = json_import_lower_error(failure);
        if actual != expected {
            failures.push(format!("{row}: {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
