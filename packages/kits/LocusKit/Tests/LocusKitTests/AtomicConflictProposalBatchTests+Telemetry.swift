import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension AtomicConflictProposalBatchTests {
    /// One tunnel.add_count per created pair, stamped with the batch's now, after commit.
    @Test
    func g9_telemetry() async throws {
        try await withIntellectusLock {
            for backend in Backend.allCases {
                let f = try await Self.makeFixture(backend)
                let estateTag = await f.store.estateUuid.uuidString
                let sink = BatchMetricSink()
                Intellectus.install(sink: sink)
                Intellectus.setEnabled(true)
                defer {
                    Intellectus.setEnabled(false)
                    Intellectus.install(sink: NoOpSink.shared)
                }

                let staleBatch = [try Self.request(f.a, f.b), try Self.request(f.c, f.d)]
                try await Self.editContent(f.storage, of: f.d, to: "d changed after analysis")
                _ = try await f.store.fileAtomicConflictProposals(staleBatch, now: Self.filedNow)
                #expect(sink.tunnelAddTimestamps(forEstate: estateTag).isEmpty,
                        "\(backend): a stale batch emits no tunnel.add_count")

                let freshD = try #require(try await f.store.getDrawer(id: f.d.id))
                let p1 = try Self.request(f.a, f.b)
                let p2 = try Self.request(f.c, freshD)
                let batchNow = Self.base.addingTimeInterval(2.5)
                let filed = try await f.store.fileAtomicConflictProposals([p1, p2], now: batchNow)
                #expect(Self.answers(filed) == [.created, .created], "\(backend): the fresh batch creates both pairs")
                let expected = [batchNow.timeIntervalSince1970, batchNow.timeIntervalSince1970]
                #expect(sink.tunnelAddTimestamps(forEstate: estateTag).sorted() == expected,
                        "\(backend): one tunnel.add_count per created pair, stamped with the batch now")

                _ = try await f.store.fileAtomicConflictProposals([p1, p2], now: Self.base.addingTimeInterval(9))
                #expect(sink.tunnelAddTimestamps(forEstate: estateTag).count == 2,
                        "\(backend): a replayed batch emits no further tunnel.add_count")
            }
        }
    }
}

/// Records every telemetry sample, so a test reads the tunnel add counts for one estate.
private final class BatchMetricSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        samples.append(sample)
    }

    /// The timestamp of each `locuskit.tunnel.add_count` sample tagged with this estate.
    func tunnelAddTimestamps(forEstate estateTag: String) -> [Double] {
        lock.lock(); defer { lock.unlock() }
        return samples.compactMap { (sample: StatSample) -> Double? in
            guard case let .metric(name, _, tags, ts) = sample,
                  name == "locuskit.tunnel.add_count", tags["estate"] == estateTag else { return nil }
            return ts
        }
    }
}
