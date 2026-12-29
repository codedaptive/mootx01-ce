import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

/// Records the StatSamples the Intellectus singleton delivers while one parity
/// check holds `withIntellectusLock`. Counts are filtered by estate tag, so
/// emissions from concurrent tests on other estates stay invisible.
private final class FoldInCaptureSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        samples.append(sample)
    }

    func count(named name: String, forEstate estateTag: String) -> Int {
        lock.lock(); defer { lock.unlock() }
        return samples.filter {
            if case let .metric(n, _, tags, _) = $0 { return n == name && tags["estate"] == estateTag }
            return false
        }.count
    }
}

@Suite("FoldInParityTests", .scratchDirectory)
struct FoldInParityTests {
    let now = Date(timeIntervalSince1970: 1_700_004_000)

    func storage(_ backend: String) -> any Storage {
        if backend == "InMemory" {
            return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        }
        return TestStorage.sqlite(TestScratch.directory.appendingPathComponent("fold-in-\(UUID()).sqlite"))
    }

    func setState(_ state: State, drawer: Drawer, storage: any Storage) async throws {
        let bitmap = (drawer.adjectiveBitmap & ~Int64(63)) | Int64(state.rawValue)
        _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    func fixture(_ storage: any Storage, state: State) async throws -> (Estate, Drawer, Drawer, [Drawer]) {
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "fold-in-owner"),
            now: now)
        func frame(_ content: String) -> CaptureFrame {
            CaptureFrame(content: content, channel: .typed, room: "fold-in-room",
                         latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fold-in-actor",
                         embeddingModelID: "minilm-v6")
        }
        let captured = try await estate.capture(frame("prior vague summary"), now: now)
        _ = try await storage.rowStore.update(table: "drawers",
            values: ["operationalBitmap": .bitmap(captured.operationalBitmap | DrawerFeatureFlags.isVague.rawValue)],
            where: .eq(Column(table: "drawers", name: "id"), .text(captured.id)))
        try await setState(state, drawer: captured, storage: storage)
        let prior = try #require(try await estate._peekDrawer(id: captured.id))
        var constituents: [Drawer] = []
        for index in 1...3 {
            constituents.append(try await estate.capture(frame("constituent \(index)"), now: now))
        }
        let v2 = Drawer(id: UUID().uuidString, content: "enlarged vague summary",
                        parentNodeId: prior.parentNodeId, addedBy: "fold-in-actor", filedAt: now,
                        embeddingModelID: "minilm-v6", operationalBitmap: DrawerFeatureFlags.isVague.rawValue,
                        lineageID: prior.lineageID)
        return (estate, prior, v2, constituents)
    }

    func fold(_ estate: Estate, prior: Drawer, v2: Drawer, constituents: [Drawer]) async throws {
        try await estate.foldInTransactionally(vagueV2: v2, priorVagueID: prior.id,
            enlargedConstituentIDs: constituents.map(\.id), addedBy: "fold-in-actor", now: now)
    }

    // MARK: - Helpers for the consolidation and fold-in parity twins (R-14 names; LOCUSKIT_SPEC § 5 B-2, R-222)

    var owner: OwnerCredentials { OwnerCredentials(ownerIdentifier: "fold-in-owner") }

    func captureFrame(_ content: String, lineageID: LineageID? = nil) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: "fold-in-room",
                     latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fold-in-actor",
                     embeddingModelID: "minilm-v6", lineageID: lineageID)
    }

    /// Three constituents captured through the shipped verb, so each one is
    /// OR-ed into container coverage the way a real capture is.
    func captureConstituents(_ estate: Estate) async throws -> [Drawer] {
        var drawers: [Drawer] = []
        for index in 1...3 {
            drawers.append(try await estate.capture(captureFrame("constituent \(index)"), now: now))
        }
        return drawers
    }

    /// A vague drawer for consolidation or fold-in, filed under `parentNodeId`.
    func makeVague(parentNodeId: String, lineageID: UUID = UUID()) -> Drawer {
        Drawer(id: UUID().uuidString, content: "vague summary", parentNodeId: parentNodeId,
               addedBy: "fold-in-actor", filedAt: now, embeddingModelID: "minilm-v6",
               operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: lineageID)
    }

    /// Runs `body` with capture telemetry enabled and a capturing sink installed,
    /// holding the process-wide Intellectus lock. Returns how many
    /// `locuskit.drawer.capture_count` metrics this estate emitted during `body`.
    func countCaptureTelemetry(_ estate: Estate,
                               during body: () async throws -> Void) async throws -> Int {
        let estateTag = await estate.store.estateUuid.uuidString
        return try await withIntellectusLock {
            let sink = FoldInCaptureSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            try await body()
            return sink.count(named: "locuskit.drawer.capture_count", forEstate: estateTag)
        }
    }

    /// The refusal must be an `invalidContent` that names bit 30 (vault class).
    func expectVaultClassRefusal(_ error: any Error, label: String) {
        guard let locusError = error as? LocusKitError, case .invalidContent(let reason) = locusError else {
            Issue.record("\(label): expected an invalidContent vault-class refusal, got \(error)")
            return
        }
        #expect(reason.contains("bit 30"), "\(label): the refusal must name bit 30; got \(reason)")
    }
}
