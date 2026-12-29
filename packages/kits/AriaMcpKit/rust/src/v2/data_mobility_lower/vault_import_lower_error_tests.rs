// codechi:test zut
use persistence_kit::StorageErrorClass;
use vault_kit::VaultKitError;

use super::vault_import_lower_error::vault_import_lower_error;
use crate::v2::data_mobility::{V2ImportLowerError, V2StorageRefusal};

fn storage_failure(class: StorageErrorClass, reason: &str) -> VaultKitError {
    VaultKitError::StorageFailure { verb: "captureBatch".to_owned(), class, reason: reason.to_owned() }
}

fn busy(cause: &str) -> V2ImportLowerError {
    V2ImportLowerError::Storage {
        refusal: V2StorageRefusal {
            code: "storage_busy",
            message: "The estate's storage is busy.".to_owned(),
            retryable: true,
        },
        cause: cause.to_owned(),
    }
}

#[test]
fn vault_import_lower_error_reads_the_storage_class_not_the_text() {
    let mut failures = Vec::new();
    for (row, failure, cause, expected) in [
        (
            "transaction conflict",
            storage_failure(
                StorageErrorClass::TransactionConflict,
                "transaction conflict: still open at /secret/path",
            ),
            "cause-1",
            busy("cause-1"),
        ),
        (
            "pool exhausted",
            storage_failure(StorageErrorClass::PoolExhausted, "no connection"),
            "cause-2",
            busy("cause-2"),
        ),
        (
            "backend unavailable",
            storage_failure(StorageErrorClass::BackendUnavailable, "disk gone"),
            "cause-3",
            V2ImportLowerError::Storage {
                refusal: V2StorageRefusal {
                    code: "storage_unavailable",
                    message: "The estate's storage is unavailable.".to_owned(),
                    retryable: false,
                },
                cause: "cause-3".to_owned(),
            },
        ),
        (
            "row not found",
            storage_failure(StorageErrorClass::RowNotFound, "no row"),
            "cause-4",
            V2ImportLowerError::Unavailable("cause-4".to_owned()),
        ),
        (
            "verb error whose text names a storage class",
            VaultKitError::VerbError(storage_failure(StorageErrorClass::TransactionConflict, "x").to_string()),
            "cause-5",
            V2ImportLowerError::Unavailable("cause-5".to_owned()),
        ),
        (
            "adapter error whose text names a storage class",
            VaultKitError::AdapterError("backend unavailable: disk gone".to_owned()),
            "cause-6",
            V2ImportLowerError::Unavailable("cause-6".to_owned()),
        ),
    ] {
        let actual = vault_import_lower_error(&failure, cause.to_owned());
        if actual != expected {
            failures.push(format!("{row}: {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
