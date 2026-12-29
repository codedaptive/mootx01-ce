//! `storage_refusal`: classify a storage error's class as a storage refusal.

use persistence_kit::StorageErrorClass;

use super::V2StorageRefusal;

/// The refusal a storage error's class surfaces, or `None` when it must stay
/// opaque. Contention is `storage_busy` (retryable) and an unavailable backend
/// is `storage_unavailable`; every other class stays opaque. Each class gives
/// a fixed message; nothing is copied from the failure.
pub fn storage_refusal(class: StorageErrorClass) -> Option<V2StorageRefusal> {
    match class {
        StorageErrorClass::TransactionConflict | StorageErrorClass::PoolExhausted => Some(V2StorageRefusal {
            code: "storage_busy",
            message: "The estate's storage is busy.".to_owned(),
            retryable: true,
        }),
        StorageErrorClass::BackendUnavailable => Some(V2StorageRefusal {
            code: "storage_unavailable",
            message: "The estate's storage is unavailable.".to_owned(),
            retryable: false,
        }),
        _ => None,
    }
}
