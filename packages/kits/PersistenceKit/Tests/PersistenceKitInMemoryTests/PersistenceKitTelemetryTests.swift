// PersistenceKitTelemetryTests.swift
//
// Integration tests for the IntellectusLib telemetry emission from PersistenceKit.
//
// These tests cover the InMemory backend, which populates:
//   rowCount, blobCount, transactionRollbackCount,
//   logicalSizeBytes, capturedAt.
//
// Test sections:
//   §1 Disabled gate: with monitoring OFF, reportStorageStats must not
//      emit any metrics. StorageStats result must be unchanged.
//   §2 Enabled gate: with monitoring ON and a capturing sink, the
//      correct metrics arrive with expected shapes.
//   §3 Metric shapes: names, tags, and values in the
//      persistence.db.* namespace.
//   §4 Conformance: StorageStats is identical whether or not
//      monitoring is enabled — telemetry MUST NOT affect storage state.
// §1 and §2 are in this file, §3 in PKTelemetryInMemoryShapeTests.swift and §4
// in PKTelemetryInMemoryConformanceTests.swift; the capturing sink and the
// schema they share are in Support/TelemetryFixtures.swift.
//
// CRITICAL — Global singleton isolation:
//   Intellectus is a process-wide singleton (enabled flag + installed sink).
//   Swift Testing runs suites in PARALLEL by default. Tests that toggle
//   the enabled flag or install a capturing sink will corrupt each other's
//   exact-count assertions unless they are all serialized under one lock.
//
//   Strategy: every test body that touches the Intellectus singleton OR
//   calls reportStorageStats holds GlobalTestLock.shared for its entire
//   duration. The @Suite(.serialized) annotation prevents concurrent
//   execution WITHIN a suite. GlobalTestLock prevents interleaving
//   across this target's suites, and across the SQLite telemetry suites
//   too when both targets share one test process (see GlobalTestLock.swift).

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitConformance
import IntellectusLib

// MARK: - §1 Disabled gate

/// With monitoring OFF, reportStorageStats must not emit any samples.
/// The StorageStats result must be identical to when monitoring is on.
@Suite("§1 PersistenceKitTelemetry — disabled gate (InMemory)", .serialized)
struct PKTelemetryInMemoryDisabledTests {

    @Test("reportStorageStats does not emit when monitoring is disabled")
    func noEmitWhenDisabled() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storage.open(schema: schema)

            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(false)

            let now = Date(timeIntervalSince1970: 1_700_000_000)
            await reportStorageStats(storage, estateID: "test-estate", now: now)

            #expect(sink.count == 0,
                "reportStorageStats must not emit when monitoring is disabled")

            Intellectus.install(sink: NoOpSink.shared)
        }
    }

    @Test("stats() result is unchanged when monitoring is disabled")
    func statsResultUnchangedWhenDisabled() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storage.open(schema: schema)

            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(false)

            let now = Date(timeIntervalSince1970: 1_700_000_000)
            let stats = await storage.stats(now: now)

            #expect(stats.capturedAt == now, "capturedAt must match the injected timestamp")
            #expect(stats.rowCount == 0, "rowCount must be 0 on empty storage")

            Intellectus.install(sink: NoOpSink.shared)
        }
    }
}

// MARK: - §2 Enabled gate

/// With monitoring ON and a capturing sink, each reportStorageStats call
/// must emit the expected metrics.
@Suite("§2 PersistenceKitTelemetry — enabled gate (InMemory)", .serialized)
struct PKTelemetryInMemoryEnabledTests {

    @Test("reportStorageStats emits at least one metric when monitoring is enabled")
    func emitsMetricsWhenEnabled() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storage.open(schema: schema)

            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)

            let now = Date(timeIntervalSince1970: 1_700_000_000)
            await reportStorageStats(storage, estateID: "test-estate", now: now)

            // Filter to persistence.db.* only — lower-layer kits may emit
            // other metrics when monitoring is enabled.
            let pkCount = sink.count(prefix: "persistence.db.")
            #expect(pkCount > 0,
                "reportStorageStats must emit at least one persistence.db.* metric when enabled; got \(pkCount)")

            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
    }

    @Test("reportStorageStats emits size_bytes metric when enabled")
    func emitsSizeBytes() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storage.open(schema: schema)

            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)

            let now = Date(timeIntervalSince1970: 1_700_000_000)
            await reportStorageStats(storage, estateID: "test-estate", now: now)

            let pkSamples = sink.samples(prefix: "persistence.db.")
            let sizeMetrics = pkSamples.filter {
                if case let .metric(name, _, _, _) = $0 { return name == "persistence.db.size_bytes" }
                return false
            }
            #expect(sizeMetrics.count == 1,
                "reportStorageStats must emit exactly one persistence.db.size_bytes; got \(sizeMetrics.count)")

            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
    }

    @Test("reportStorageStats emits row_count after inserts")
    func emitsRowCountAfterInserts() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storage.open(schema: schema)

            // Insert some rows with monitoring OFF so the row store is populated.
            Intellectus.setEnabled(false)
            for _ in 0..<3 {
                _ = try await storage.rowStore.insert(
                    table: "items",
                    values: ["id": .uuid(UUID()), "payload": .text("hello")]
                )
            }

            // Enable monitoring and call reportStorageStats.
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)

            let now = Date(timeIntervalSince1970: 1_700_000_000)
            await reportStorageStats(storage, estateID: "test-estate", now: now)

            let pkSamples = sink.samples(prefix: "persistence.db.")
            let rowCountMetrics = pkSamples.filter {
                if case let .metric(name, _, _, _) = $0 { return name == "persistence.db.row_count" }
                return false
            }
            #expect(rowCountMetrics.count == 1,
                "must emit exactly one persistence.db.row_count; got \(rowCountMetrics.count)")

            if case let .metric(_, value, _, _) = rowCountMetrics.first! {
                #expect(value == 3.0, "row_count must equal 3 (one per insert); got \(value)")
            }

            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
    }
}
