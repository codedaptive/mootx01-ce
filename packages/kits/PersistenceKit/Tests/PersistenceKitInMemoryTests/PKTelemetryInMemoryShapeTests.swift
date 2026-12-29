// PKTelemetryInMemoryShapeTests.swift
//
// §3 of the InMemory telemetry tests: metric names, tags and values. The
// sections and the singleton-isolation strategy are described in
// PersistenceKitTelemetryTests.swift.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitConformance
import IntellectusLib

// MARK: - §3 Metric shapes

/// The emitted metrics must carry the expected names, tags, and value shapes.
@Suite("§3 PersistenceKitTelemetry — metric shapes (InMemory)", .serialized)
struct PKTelemetryInMemoryShapeTests {

    @Test("size_bytes metric carries kit=PersistenceKit and estate tags")
    func sizeBytesHasCorrectTags() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storage.open(schema: schema)

            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)

            let now = Date(timeIntervalSince1970: 1_700_000_000)
            let estateID = "my-test-estate"
            await reportStorageStats(storage, estateID: estateID, now: now)

            let pkSamples = sink.samples(prefix: "persistence.db.")
            let sizeMetric = pkSamples.first {
                if case let .metric(name, _, _, _) = $0 { return name == "persistence.db.size_bytes" }
                return false
            }

            guard let sm = sizeMetric,
                  case let .metric(name, value, tags, ts) = sm else {
                Issue.record("expected persistence.db.size_bytes metric")
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
                return
            }

            #expect(name == "persistence.db.size_bytes")
            #expect(value >= 0.0, "size_bytes must be non-negative; got \(value)")
            #expect(tags["kit"] == "PersistenceKit",
                "size_bytes must carry kit=PersistenceKit tag")
            #expect(tags["estate"] == estateID,
                "size_bytes must carry estate=\(estateID) tag")
            #expect(ts == now.timeIntervalSince1970,
                "ts must equal now.timeIntervalSince1970")

            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
    }

    @Test("SQLite-specific metrics are absent for InMemory backend")
    func sqliteMetricsAbsentForInMemory() async throws {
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
            let sqliteNames = ["persistence.db.page_size", "persistence.db.page_count",
                               "persistence.db.freelist_pages", "persistence.db.wal_frames",
                               "persistence.db.lock_contention"]
            for sqliteName in sqliteNames {
                let found = pkSamples.contains {
                    if case let .metric(name, _, _, _) = $0 { return name == sqliteName }
                    return false
                }
                #expect(!found, "\(sqliteName) must not be emitted for InMemory backend")
            }

            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
    }

    @Test("blob_count metric reflects stored blobs")
    func blobCountReflectsStoredBlobs() async throws {
        try await GlobalTestLock.shared.withLock {
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory
            ))
            try await storage.open(schema: schema)

            // Add blobs with monitoring off so blob store is populated.
            Intellectus.setEnabled(false)
            try await storage.blobStore.put(key: "k1", bytes: Data("hello".utf8))
            try await storage.blobStore.put(key: "k2", bytes: Data("world".utf8))

            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)

            let now = Date(timeIntervalSince1970: 1_700_000_000)
            await reportStorageStats(storage, estateID: "test-estate", now: now)

            let pkSamples = sink.samples(prefix: "persistence.db.")
            let blobMetric = pkSamples.first {
                if case let .metric(name, _, _, _) = $0 { return name == "persistence.db.blob_count" }
                return false
            }
            guard let bm = blobMetric,
                  case let .metric(_, value, _, _) = bm else {
                Issue.record("expected persistence.db.blob_count metric")
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
                return
            }
            #expect(value == 2.0, "blob_count must equal 2; got \(value)")

            Intellectus.setEnabled(false)
            Intellectus.install(sink: NoOpSink.shared)
        }
    }
}
