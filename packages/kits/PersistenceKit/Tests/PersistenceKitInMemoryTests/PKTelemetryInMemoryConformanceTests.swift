// PKTelemetryInMemoryConformanceTests.swift
//
// §4 of the InMemory telemetry tests: StorageStats is identical whether or not
// monitoring is enabled. The sections and the singleton-isolation strategy are
// described in PersistenceKitTelemetryTests.swift.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitConformance
import IntellectusLib

// MARK: - §4 Conformance gate

/// StorageStats returned by stats(now:) is identical whether or not
/// monitoring is enabled. reportStorageStats must not alter storage state.
@Suite("§4 PersistenceKitTelemetry — conformance (InMemory)", .serialized)
struct PKTelemetryInMemoryConformanceTests {

    @Test("StorageStats is identical with monitoring disabled and enabled")
    func statsIdenticalWithMonitoringOffAndOn() async throws {
        try await GlobalTestLock.shared.withLock {
            // Shared data: insert rows, blobs into both stores identically.
            let now = Date(timeIntervalSince1970: 1_700_000_000)

            // --- With monitoring OFF ---
            Intellectus.setEnabled(false)
            let storageOff = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storageOff.open(schema: schema)
            _ = try await storageOff.rowStore.insert(
                table: "items", values: ["id": .uuid(UUID()), "payload": .text("a")]
            )
            try await storageOff.blobStore.put(key: "b1", bytes: Data("data".utf8))
            await reportStorageStats(storageOff, estateID: "off-estate", now: now)
            let statsOff = await storageOff.stats(now: now)

            // --- With monitoring ON ---
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            let storageOn = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storageOn.open(schema: schema)
            _ = try await storageOn.rowStore.insert(
                table: "items", values: ["id": .uuid(UUID()), "payload": .text("a")]
            )
            try await storageOn.blobStore.put(key: "b1", bytes: Data("data".utf8))
            await reportStorageStats(storageOn, estateID: "on-estate", now: now)
            let statsOn = await storageOn.stats(now: now)

            // Stats must be structurally equivalent for the same operations.
            #expect(statsOff.rowCount == statsOn.rowCount,
                "rowCount must be equal; off=\(String(describing: statsOff.rowCount)) on=\(String(describing: statsOn.rowCount))")
            #expect(statsOff.blobCount == statsOn.blobCount,
                "blobCount must be equal")
            #expect(statsOff.capturedAt == statsOn.capturedAt,
                "capturedAt must be equal")

            // Metrics were emitted on the ON path.
            let pkCount = sink.count(prefix: "persistence.db.")
            #expect(pkCount > 0, "at least one persistence.db.* metric must be emitted when monitoring is enabled")

            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
    }

    @Test("reportStorageStats does not modify the backend storage state")
    func reportDoesNotModifyStorage() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storage.open(schema: schema)

            // Capture stats before calling reportStorageStats.
            let now = Date(timeIntervalSince1970: 1_700_000_000)
            let before = await storage.stats(now: now)

            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            await reportStorageStats(storage, estateID: "test-estate", now: now)
            Intellectus.setEnabled(false)

            // Capture stats after — row/blob counts must be unchanged.
            let after = await storage.stats(now: now)

            #expect(before.rowCount == after.rowCount,
                "rowCount must be unchanged by reportStorageStats")
            #expect(before.blobCount == after.blobCount,
                "blobCount must be unchanged by reportStorageStats")

            Intellectus.install(sink: NoOpSink.shared)
        }
    }
}
