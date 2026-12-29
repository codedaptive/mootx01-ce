// SensitivityReadErrorKindTests.swift
//
// The read-error diagnostic of `SensitivityFilteredStorage`: `readErrorKind`
// names a PersistenceKit `StorageError` by its fixed case name only.
// Rust twin: `read_error_kinds_never_include_error_payloads` in
// `rust/src/sensitivity_filtered_storage/tests.rs`, paired by name (R-14).

import Testing
import PersistenceKit
@testable import LocusKit

/// A read-error diagnostic carries only the fixed case name, never stored data.
@Suite struct SensitivityReadErrorKindTests {
    /// Twin of the Rust test: every free-text payload is a marker the kind must not contain.
    @Test func readErrorKindsNeverIncludeErrorPayloads() {
        let marker = "private-stored-value-marker"
        let vectors: [(StorageError, String)] = [
            (.backendUnavailable(reason: marker), "backendUnavailable"),
            (.backendError(underlying: marker), "backendError"),
            (.corruptStoredValue(table: marker, column: marker, storedText: marker), "corruptStoredValue"),
            (.undeclaredColumn(table: marker, column: marker), "undeclaredColumn"),
            (.notAPersistenceKitStore(location: marker), "notAPersistenceKitStore"),
        ]
        for (error, kind) in vectors {
            #expect(readErrorKind(error) == kind)
            #expect(!readErrorKind(error).contains(marker))
        }
        let layout = readErrorKind(StorageError.storageLayoutRequiresMigration(storedVersion: 4242, currentVersion: 9191))
        #expect(layout == "storageLayoutRequiresMigration")
        #expect(!layout.contains("4242") && !layout.contains("9191"))
        let frozen = readErrorKind(StorageError.frozenSchemaRequiresMigration(kitID: marker, storedVersion: 4343, declaredVersion: 9292))
        #expect(frozen == "frozenSchemaRequiresMigration")
        #expect(!frozen.contains(marker) && !frozen.contains("4343") && !frozen.contains("9292"))
    }
}
