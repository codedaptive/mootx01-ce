// StatsStoreLifecycleUnitTests.swift
//
// Vector 5 of OBSERVERSINK_SPEC §9 item 18: how StatsStore recognises its
// not-open refusal. It opens no store. The other six vectors open a real
// store and are in the integration target's StatsStoreLifecycleTests.swift.

import Testing
import PersistenceKit
import ObserverSink

/// The refusal reason, spelled out so a change to the constant fails here.
/// Byte-identical to the Rust port's `StatsStore::NOT_OPEN_REASON`.
private let expectedNotOpenReason =
    "StatsStore is not open: call open() before any read or write; a closed store cannot be reopened"

@Suite("StatsStore lifecycle")
struct StatsStoreLifecycleTests {

    @Test func migrationRequiredDescription() {
        let error = ObserverSinkError.migrationRequired(stored: 6, required: 7)
        #expect(error.description == "ObserverSink stats store schema version 6 is below 7; run mootx01 upgrade")
    }

    @Test func notOpenRefusalIsIdentified() {
        #expect(StatsStore.notOpenReason == expectedNotOpenReason)
        #expect(StatsStore.isNotOpenRefusal(StorageError.backendUnavailable(reason: StatsStore.notOpenReason)))
        #expect(StatsStore.isNotOpenRefusal(ObserverSinkError.storage(.backendUnavailable(reason: expectedNotOpenReason))))
        #expect(!StatsStore.isNotOpenRefusal(ObserverSinkError.storage(.backendUnavailable(reason: "disk unplugged"))))
        #expect(!StatsStore.isNotOpenRefusal(ObserverSinkError.migrationRequired(stored: 6, required: 7)))
        #expect(!StatsStore.isNotOpenRefusal(StorageError.backendUnavailable(reason: "disk unplugged")))
        #expect(!StatsStore.isNotOpenRefusal(StorageError.backendError(underlying: StatsStore.notOpenReason)))
    }
}
