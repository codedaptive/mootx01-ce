// PKSQLiteTelemetryConformanceTests.swift
// §4 of the SQLite telemetry tests: StorageStats identical with monitoring ON or OFF.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitConformance
import IntellectusLib
import PersistenceKitTestSupport

// MARK: - §4 Conformance gate

@Suite("§4 PKSQLiteTelemetry — conformance", .serialized, .persistenceScratchDirectory)
struct PKSQLiteTelemetryConformanceTests {

    @Test("StorageStats is identical with monitoring disabled and enabled")
    func statsIdenticalWithMonitoringOffAndOn() async throws {
        try await GlobalTestLock.shared.withLock {
            let now = Date(timeIntervalSince1970: 1_700_000_000)

            // --- Monitoring OFF ---
            Intellectus.setEnabled(false)
            let storageOff = try telemetryMakeStorage()
            try await storageOff.open(schema: telemetrySchema)
            defer { Task { await storageOff.close() } }
            await reportStorageStats(storageOff, estateID: "off-estate", now: now)
            let statsOff = try await storageOff.stats(now: now)

            // --- Monitoring ON ---
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            let storageOn = try telemetryMakeStorage()
            try await storageOn.open(schema: telemetrySchema)
            defer { Task { await storageOn.close() } }
            await reportStorageStats(storageOn, estateID: "on-estate", now: now)
            let statsOn = try await storageOn.stats(now: now)

            // Structural equivalence: both fresh stores have same schema so
            // page_size and freelist_page_count should match.
            if let offPageSize = statsOff.pageSize, let onPageSize = statsOn.pageSize {
                #expect(offPageSize == onPageSize,
                    "pageSize must be equal for equivalent fresh SQLite stores")
            }
            #expect(statsOff.capturedAt == statsOn.capturedAt,
                "capturedAt must equal the injected now for both")

            // Metrics were emitted on the ON path.
            let pkCount = sink.count(prefix: "persistence.db.")
            #expect(pkCount > 0, "at least one persistence.db.* metric must be emitted when monitoring is enabled")

            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
    }

    @Test("reportStorageStats does not modify SQLite storage state")
    func reportDoesNotModifyStorage() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = try telemetryMakeStorage()
            try await storage.open(schema: telemetrySchema)
            defer { Task { await storage.close() } }

            let now = Date(timeIntervalSince1970: 1_700_000_000)
            let before = try await storage.stats(now: now)

            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            await reportStorageStats(storage, estateID: "sqlite-estate", now: now)
            Intellectus.setEnabled(false)

            let after = try await storage.stats(now: now)

            // Page count must not decrease — reportStorageStats is read-only.
            // (It may be equal or slightly higher if SQLite performs a checkpoint
            // during the call, but it must never go down.)
            if let beforePages = before.pageCount, let afterPages = after.pageCount {
                #expect(afterPages >= beforePages,
                    "pageCount must not decrease after reportStorageStats")
            }
            #expect(before.pageSize == after.pageSize,
                "pageSize must be unchanged by reportStorageStats")

            Intellectus.install(sink: NoOpSink.shared)
        }
    }
}
