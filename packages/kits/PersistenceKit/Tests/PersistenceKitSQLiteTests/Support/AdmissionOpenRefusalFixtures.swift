// AdmissionOpenRefusalFixtures.swift
// AdmissionOpenTests setup: the expected-refusal checks and the zero-length-main refusal text.

import CryptoKit
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

/// True when `body` throws `StorageError.backendError`. Any other outcome is
/// recorded as an issue naming `what`.
func throwsBackendError(_ what: String, _ body: () async throws -> Void) async -> Bool {
    do {
        try await body()
        Issue.record("\(what): expected StorageError.backendError, but the call returned")
    } catch StorageError.backendError {
        return true
    } catch {
        Issue.record("\(what): expected StorageError.backendError, got \(error)")
    }
    return false
}

/// True when `body` throws the admission's own refusal: `StorageError.backendError`
/// whose text says the admitted storage is not activated. SQLite's own read-only
/// refusal (`query_only`) is also a `backendError`, so the text is what shows the
/// admission's guard ran first. Any other outcome is recorded as an issue naming
/// `what`.
func throwsNotActivated(_ what: String, _ body: () async throws -> Void) async -> Bool {
    do {
        try await body()
        Issue.record("\(what): expected the not-activated backendError, but the call returned")
    } catch StorageError.backendError(let underlying) where underlying.contains("admitted storage is not activated") {
        return true
    } catch {
        Issue.record("\(what): expected the not-activated backendError, got \(error)")
    }
    return false
}

/// The text the admission's refusal of a zero-length main file beside a `-wal`
/// that is not empty carries in both ports (the Rust twin's `ZERO_MAIN_WAL_TEXT`
/// is its prefix).
let zeroMainWALText = "zero-length main file beside a -wal that is not empty"

/// For `configuration`, the `admit` outcome when it is NOT `invalidConfiguration`:
/// the returned list names it, and is empty when `admit` refuses as it should.
/// Twin of the admit half of the Rust `not_refused_as_invalid_configuration`.
func admitNotRefusedAsInvalidConfiguration(_ label: String, _ configuration: EstateConfiguration) async -> [String] {
    do {
        let admitted = try SQLiteStorage.admit(configuration: configuration)
        let state = admitted.map { String(describing: $0.admittedFileState) } ?? "nil"
        await admitted?.close()
        return ["\(label): admit returned \(state)"]
    } catch StorageError.invalidConfiguration {
        return []
    } catch {
        return ["\(label): admit threw \(error)"]
    }
}
