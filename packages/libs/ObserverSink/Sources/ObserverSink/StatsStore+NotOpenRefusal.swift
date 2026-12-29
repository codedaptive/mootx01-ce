// StatsStore+NotOpenRefusal.swift
//
// StatsStore.notOpenReason and StatsStore.isNotOpenRefusal(_:): the not-open refusal's reason and the predicate that recognises it.

import PersistenceKit

extension StatsStore {
    /// The reason carried by the refusal every public I/O method throws when
    /// this instance is not open (before `open()` succeeds, or after `close()`).
    ///
    /// The refusal is `StorageError.backendUnavailable(reason: notOpenReason)`.
    /// The text is byte-identical to the Rust port's `StatsStore::NOT_OPEN_REASON`.
    public static let notOpenReason =
        "StatsStore is not open: call open() before any read or write; a closed store cannot be reopened"

    public static func isNotOpenRefusal(_ error: any Error) -> Bool {
        switch error {
        case StorageError.backendUnavailable(let reason),
             ObserverSinkError.storage(.backendUnavailable(let reason)):
            reason == notOpenReason
        default:
            false
        }
    }
}
