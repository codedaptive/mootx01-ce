// codechi:test rit
use aria_mcp::v2::data_mobility::*;
use persistence_kit::StorageErrorClass;
use serving_lib::JsonValue;

use super::support::{arguments, Authority, Lower};

fn busy() -> V2StorageRefusal {
    V2StorageRefusal { code: "storage_busy", message: "The estate's storage is busy.".to_owned(), retryable: true }
}

fn unavailable() -> V2StorageRefusal {
    V2StorageRefusal {
        code: "storage_unavailable",
        message: "The estate's storage is unavailable.".to_owned(),
        retryable: false,
    }
}

fn json_import(error: V2JsonImportLowerError) -> Result<V2DataMobilityResult, V2DataMobilityError> {
    let request =
        V2JsonImportRequest::decode(&arguments([("path", JsonValue::String("/tmp/seed.json".to_owned()))])).unwrap();
    V2DataMobilityService::new(Authority::default(), Lower { json_error: Some(error), ..Lower::new() })
        .json_import(request)
}

fn palace_import(error: V2ImportLowerError) -> Result<V2DataMobilityResult, V2DataMobilityError> {
    let request =
        V2PalaceImportRequest::decode(&arguments([("palace_path", JsonValue::String("/tmp/palace".to_owned()))]))
            .unwrap();
    V2DataMobilityService::new(Authority::default(), Lower { palace_error: Some(error), ..Lower::new() })
        .palace_import(request)
}

fn vault_import(error: V2ImportLowerError) -> Result<V2DataMobilityResult, V2DataMobilityError> {
    let request =
        V2VaultImportRequest::decode(&arguments([("vaultPath", JsonValue::String("/tmp/vault".to_owned()))])).unwrap();
    V2DataMobilityService::new(Authority::default(), Lower { vault_error: Some(error), ..Lower::new() })
        .vault_import(request)
}

#[test]
fn storage_refusal_reads_the_storage_class() {
    let mut failures = Vec::new();
    for (class, expected) in [
        (StorageErrorClass::BackendUnavailable, Some(unavailable())),
        (StorageErrorClass::PoolExhausted, Some(busy())),
        (StorageErrorClass::TransactionConflict, Some(busy())),
        (StorageErrorClass::RowNotFound, None),
        (StorageErrorClass::DuplicateKey, None),
        (StorageErrorClass::InvalidQuery, None),
    ] {
        let actual = storage_refusal(class);
        if actual != expected {
            failures.push(format!("{class:?}: {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn import_lower_failures_keep_their_storage_class() {
    let mut failures = Vec::new();
    for (row, actual, expected) in [
        (
            "json import, storage busy",
            json_import(V2JsonImportLowerError::Storage { refusal: busy(), cause: "json conflict".to_owned() }),
            V2DataMobilityError::Storage { refusal: busy(), cause: "json conflict".to_owned() },
        ),
        (
            "palace import, storage busy",
            palace_import(V2ImportLowerError::Storage { refusal: busy(), cause: "palace conflict".to_owned() }),
            V2DataMobilityError::Storage { refusal: busy(), cause: "palace conflict".to_owned() },
        ),
        (
            "palace import, storage unavailable",
            palace_import(V2ImportLowerError::Storage { refusal: unavailable(), cause: "palace disk".to_owned() }),
            V2DataMobilityError::Storage { refusal: unavailable(), cause: "palace disk".to_owned() },
        ),
        (
            "vault import, storage busy",
            vault_import(V2ImportLowerError::Storage { refusal: busy(), cause: "vault pool".to_owned() }),
            V2DataMobilityError::Storage { refusal: busy(), cause: "vault pool".to_owned() },
        ),
        (
            "vault import, storage unavailable",
            vault_import(V2ImportLowerError::Storage { refusal: unavailable(), cause: "vault disk".to_owned() }),
            V2DataMobilityError::Storage { refusal: unavailable(), cause: "vault disk".to_owned() },
        ),
        (
            "palace import, unavailable",
            palace_import(V2ImportLowerError::Unavailable("palace bridge failed".to_owned())),
            V2DataMobilityError::Unavailable("palace bridge failed".to_owned()),
        ),
        (
            "vault import, unavailable",
            vault_import(V2ImportLowerError::Unavailable("vault bridge failed".to_owned())),
            V2DataMobilityError::Unavailable("vault bridge failed".to_owned()),
        ),
    ] {
        if actual != Err(expected.clone()) {
            failures.push(format!("{row}: {actual:?}, expected Err({expected:?})"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
