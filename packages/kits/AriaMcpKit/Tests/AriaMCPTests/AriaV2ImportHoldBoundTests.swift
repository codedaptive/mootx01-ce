// AriaV2ImportHoldBoundTests.swift
//
// Storage failures, raw or remapped by GLK, give fixed text per class;
// row or query failures stay opaque.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import ServingLib
import Synchronization
import Testing
@testable import AriaMCP
@testable import PersistenceKitSQLite
@testable import VaultKit

@Suite("ARIA v2 import storage refusals", .scratchDirectory)
struct AriaV2ImportHoldBoundTests {
    private struct ThrowingAuthority: AriaV2DataMobilityAuthority {
        let error: any Error
        func execute(_ request: AriaV2DataMobilityRequest) async throws -> AriaV2DataMobilityOutcome { throw error }
    }

    private final class CapturedLines: Sendable {
        let storage = Mutex<[String]>([])
    }

    private func refusal(_ error: any Error) async throws -> [String: JSONValue] {
        let result = try await AriaV2DataMobility(authority: ThrowingAuthority(error: error)).execute(
            tool: "moot_json_import", arguments: .object(["path": .string("/tmp/seed.json")]))
        #expect(result.objectValue?["isError"] == .bool(true))
        return try #require(result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue)
    }

    @Test("a remapped storage failure returns fixed class text and logs its cause", arguments: [
        (StorageErrorClass.transactionConflict, "storage_busy", true, "The estate's storage is busy."),
        (.poolExhausted, "storage_busy", true, "The estate's storage is busy."),
        (.backendUnavailable, "storage_unavailable", false, "The estate's storage is unavailable."),
        (.rowNotFound, "mobility_unavailable", false, "The requested data-mobility operation is unavailable in the selected estate."),
    ])
    func remappedStorageFailureUsesClassCodeAndFixedText(
        storageClass: StorageErrorClass, code: String, retryable: Bool, message: String
    ) async throws {
        let lines = CapturedLines()
        let reason = "transactionConflict(detail: \"nested transactions not supported\") at /secret/path"
        let error = try await StderrLogger.$lineObserver.withValue({ line in
            lines.storage.withLock { $0.append(line) }
        }) {
            try await refusal(VerbError.underlyingStorageFailure(
                verb: "captureBatch", class: storageClass, reason: reason))
        }
        #expect(error["code"] == .string(code))
        #expect(error["retryable"] == .bool(retryable))
        #expect(error["message"] == .string(message))
        let captured = lines.storage.withLock { $0 }
        #expect(captured.count == 1)
        let line = try #require(captured.first)
        #expect(line.hasPrefix("[aria-mcp] moot_json_import refused: "))
        #expect(line.contains(reason))
    }

    @Test("raw storage failures return fixed class text", arguments: [
        (StorageError.transactionConflict(detail: "nested transactions not supported"), "storage_busy", true, "The estate's storage is busy."),
        (StorageError.backendUnavailable(reason: "disk is full at /secret/path"), "storage_unavailable", false, "The estate's storage is unavailable."),
    ])
    func rawStorageFailureUsesClassCodeAndFixedText(
        failure: StorageError, code: String, retryable: Bool, message: String
    ) async throws {
        let error = try await refusal(failure)
        #expect(error["code"] == .string(code))
        #expect(error["retryable"] == .bool(retryable))
        #expect(error["message"] == .string(message))
    }

    @Test("storage refusals name no row, path or content", arguments: [
        (StorageError.backendUnavailable(reason: "disk is full at /secret/path"), Optional("storage_unavailable"), Optional(false), Optional("The estate's storage is unavailable.")),
        (StorageError.poolExhausted(timeout: 5), "storage_busy", true, "The estate's storage is busy."),
        (StorageError.rowNotFound(table: "drawers", key: "k"), nil, nil, nil),
        (StorageError.duplicateKey(table: "drawers", key: "k"), nil, nil, nil),
        (StorageError.invalidQuery(detail: "secret column"), nil, nil, nil),
    ])
    func storageRefusalClassesNameNoRowPathOrContent(
        failure: StorageError, code: String?, retryable: Bool?, message: String?
    ) {
        let refusal = AriaV2DataMobilityLower.storageRefusal(failure.errorClass)
        if code == nil {
            #expect(refusal == nil)
        } else {
            #expect(refusal?.code == code)
            #expect(refusal?.retryable == retryable)
            #expect(refusal?.message == message)
        }
    }
}
