// One test helper (S241Fixture) with its nested Backend, Pair, PolicyRecorder and Vectors types, shared by the S-241 suites and kept whole (292 lines).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

/// Fixtures shared by the S-241 proposal suites: a two-drawer filing pair per backend,
/// the replay-label grammar as the contract states it, and the reader for
/// `Conformance/conflict_proposal_v1.json`. The grammar here is written from the S-241
/// contract, independently of the filer, to avoid reusing its label encoder in assertions.
enum S241Fixture {

    static let base = Date(timeIntervalSince1970: 1_700_000_000)
    /// The filing time the single and batch suites use.
    static let filedNow = base.addingTimeInterval(1)
    static let renewalID = "tier2:negation_asymmetry@1"
    static let replayOne = "aria-v2:4837c937a4aca9253c18772e0e5a771d440680b3008a49c5f15ee8d61074b30c"
    static let replayTwo = "aria-v2:0000000000000000000000000000000000000000000000000000000000000001"
    static let marker = " [locus-proposal:v1;replay="
    static let tombstone = base.addingTimeInterval(5)

    enum Backend: String, CaseIterable, Sendable {
        case sqlite
        case inMemory
    }

    /// A storage, its store, and the two drawers the filing pair is made of.
    struct Pair {
        let store: DrawerStore
        let storage: any Storage
        let source: Drawer
        let target: Drawer
        let wing: UUID
    }

    static func makeStorage(_ backend: Backend) -> any Storage {
        switch backend {
        case .sqlite:
            return TestStorage.sqlite(TestStorage.tempURL())
        case .inMemory:
            return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        }
    }

    static func pair(_ backend: Backend) async throws -> Pair {
        let storage = makeStorage(backend)
        let store = try await DrawerStore(storage: storage, now: base)
        return try await seed(storage: storage, store: store)
    }

    /// An estate on a SQLite file, seeded through its own store.
    static func estatePair() async throws -> (estate: Estate, pair: Pair) {
        let dir = TestScratch.directory.appendingPathComponent("s241-estate-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let storage = TestStorage.sqlite(dir.appendingPathComponent("estate.sqlite3"))
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: base)
        let pair = try await seed(storage: storage, store: await estate.store)
        return (estate, pair)
    }

    /// One root, wing and room, and the source and target filed into the room at `base`.
    static func seed(storage: any Storage, store: DrawerStore) async throws -> Pair {
        let nodes = NodeStore(storage: storage)
        let root = try await nodes.createRoot(displayName: "Estate", now: base)
        let wing = try await nodes.createNode(displayName: "Wing", parentId: root.id, now: base)
        let room = try await nodes.createNode(displayName: "Room", parentId: wing.id, now: base)
        // Hex letters guarantee that the stored-id case-change control changes bytes.
        let source = Drawer(
            id: "aaaaaaaa-0000-4000-8000-000000000001", content: "source evidence",
            parentNodeId: room.id.uuidString, addedBy: "test", filedAt: base,
            embeddingModelID: "test-model")
        let target = Drawer(
            id: "bbbbbbbb-0000-4000-8000-000000000002", content: "target evidence",
            parentNodeId: room.id.uuidString, addedBy: "test", filedAt: base,
            embeddingModelID: "test-model")
        try await store.addDrawer(source, now: base)
        try await store.addDrawer(target, now: base)
        return Pair(store: store, storage: storage, source: source, target: target, wing: wing.id)
    }

    /// The hunt's canonical pair key: both ids lowercased, sorted, joined by a double bar.
    static func pairKey(_ source: String, _ target: String) -> String {
        let ordered = [source.lowercased(), target.lowercased()].sorted()
        return "\(ordered[0])||\(ordered[1])"
    }

    /// A request for a pair. Its digests come from the production helper on the rows
    /// as given, so a test that edits a row afterwards makes the request stale.
    static func request(
        source: Drawer, target: Drawer, renewal: String = renewalID, replay: String = replayOne,
        tier: UInt8 = 2, label: String? = nil,
        decline: @escaping @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool = { _, _, _ in false }
    ) throws -> AtomicConflictProposalRequest {
        let digests = try AtomicConflictProposalRequest.digests(
            source: source, target: target, tier: tier, renewalIdentity: renewal)
        return AtomicConflictProposalRequest(
            sourceDrawerID: source.id, targetDrawerID: target.id,
            pairKey: pairKey(source.id, target.id), tier: tier,
            renewalIdentity: renewal, label: label ?? renewal, replayIdentity: replay,
            sourceDigest: digests.sourceDigest, evidenceDigest: digests.evidenceDigest,
            declineSuppresses: decline)
    }

    static func request(
        _ pair: Pair, renewal: String = renewalID, replay: String = replayOne,
        decline: @escaping @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool = { _, _, _ in false }
    ) throws -> AtomicConflictProposalRequest {
        try request(source: pair.source, target: pair.target, renewal: renewal, replay: replay, decline: decline)
    }

    /// The same request with one field replaced; the digests and the policy are kept.
    static func with(
        _ r: AtomicConflictProposalRequest, renewal: String? = nil, replay: String? = nil,
        sourceDigest: String? = nil
    ) -> AtomicConflictProposalRequest {
        AtomicConflictProposalRequest(
            sourceDrawerID: r.sourceDrawerID, targetDrawerID: r.targetDrawerID,
            pairKey: r.pairKey, tier: r.tier,
            renewalIdentity: renewal ?? r.renewalIdentity, label: r.label,
            replayIdentity: replay ?? r.replayIdentity,
            sourceDigest: sourceDigest ?? r.sourceDigest, evidenceDigest: r.evidenceDigest,
            declineSuppresses: r.declineSuppresses)
    }

    /// The stored label the contract defines: display label, marker, lowercase hex of the
    /// replay identity's UTF-8 bytes, then a closing bracket.
    static func stored(_ display: String, replay: String) -> String {
        display + marker + hex(replay) + "]"
    }

    static func hex(_ text: String) -> String {
        text.utf8.map { String(format: "%02x", $0) }.joined()
    }

    /// A contradiction on the pair at lifecycle `raw`, as the store holds it.
    static func edge(
        _ pair: Pair, id: String = UUID().uuidString, label: String, raw: Int,
        sourceId: String? = nil, targetId: String? = nil,
        tombstonedAt: Date? = nil, filedAt: Date = base
    ) -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: sourceId ?? pair.source.id,
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: targetId ?? pair.target.id,
            label: label, kind: .contradicts,
            operationalBitmap: Int64(raw << 3),
            addedBy: "test", filedAt: filedAt, tombstonedAt: tombstonedAt)
    }

    /// Physical contradiction rows, including tombstones: write-count assertions
    /// must not use `allTunnels()`, whose public view hides tombstoned rows.
    static func contradicts(_ store: DrawerStore) async throws -> [StorageRow] {
        try await store.storage.rowStore.query(
            table: "tunnels",
            where: .eq(Column(table: "tunnels", name: "kind_id"), .int(Int64(TunnelKind.contradicts.rawValue))),
            orderBy: [], limit: nil, offset: nil)
    }

    static func describe(_ outcome: AtomicConflictProposalOutcome) -> String {
        switch outcome {
        case .created: "created"
        case .existing: "existing"
        case .settled: "settled"
        case .stale: "stale"
        }
    }

    static func tunnel(_ outcome: AtomicConflictProposalOutcome) -> Tunnel? {
        switch outcome {
        case .created(let tunnel), .existing(let tunnel): tunnel
        case .settled, .stale: nil
        }
    }

    /// Overwrites one column of a drawer row, as a change after analysis.
    static func setColumn(_ storage: any Storage, drawer id: String, _ column: String, _ value: TypedValue) async throws {
        _ = try await storage.rowStore.update(
            table: "drawers", values: [column: value],
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
    }

    /// The decline policy a vector names: "allow" never suppresses, "suppress" always does.
    static func policy(_ decision: String) -> @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool {
        let suppress = decision == "suppress"
        return { _, _, _ in suppress }
    }

    /// Records each decline-policy call. The lock lets the `@Sendable` policy capture it.
    final class PolicyRecorder: @unchecked Sendable {
        struct Call {
            let tier: UInt8
            let renewal: String
            let history: [(tier: UInt8?, label: String)]
        }

        private let lock = NSLock()
        private var stored: [Call] = []

        /// A policy that records its call and answers `suppress`.
        func policy(suppress: Bool) -> @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool {
            let recorder = self
            return { tier, renewal, history in
                recorder.record(Call(tier: tier, renewal: renewal, history: history))
                return suppress
            }
        }

        var calls: [Call] {
            lock.lock(); defer { lock.unlock() }
            return stored
        }

        private func record(_ call: Call) {
            lock.lock(); defer { lock.unlock() }
            stored.append(call)
        }
    }

    // MARK: - Shared vector file

    /// The shape of `Conformance/conflict_proposal_v1.json`. Numeric drawer fields are
    /// decimal strings, so the full Int64 range survives the JSON.
    struct Vectors: Decodable {
        struct Drawer: Decodable {
            let id: String
            let parentNodeId: String
            let content: String
            let subject: String?
            let addedBy: String
            let eventTimeMs: String
            let filedAtMs: String
            let adjectiveBitmap: String
            let operationalBitmap: String
            let tombstonedAtMs: String?
        }

        struct DigestCase: Decodable {
            let name: String
            let source: Drawer
            let target: Drawer
            let tier: UInt8
            let renewalIdentity: String
            let sourceDigest: String
            let evidenceDigest: String
        }

        struct FilingCase: Decodable {
            let name: String
            let replayIdentity: String
            let renewalIdentity: String
            let storedLabel: String
            let lifecycleRaw: Int
            let tombstonedAtMs: String?
            let policy: String
            let expected: String
        }

        let version: Int
        let digestCases: [DigestCase]
        let filingCases: [FilingCase]
    }

    static func vectors() throws -> Vectors {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/conflict_proposal_v1.json")
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        return try decoder.decode(Vectors.self, from: Data(contentsOf: url))
    }

    static func int64(_ text: String) throws -> Int64 {
        try #require(Int64(text), "not a decimal integer: \(text)")
    }

    static func date(ms text: String) throws -> Date {
        ISO8601.date(epochMilliseconds: try int64(text))
    }

    /// The drawer a vector describes. Its stored fields are the ones the digest reads.
    static func drawer(_ v: Vectors.Drawer) throws -> Drawer {
        Drawer(
            id: v.id, content: v.content, parentNodeId: v.parentNodeId,
            addedBy: v.addedBy, filedAt: try date(ms: v.filedAtMs),
            eventTime: try date(ms: v.eventTimeMs), embeddingModelID: "vector",
            tombstonedAt: try v.tombstonedAtMs.map { try date(ms: $0) },
            adjectiveBitmap: try int64(v.adjectiveBitmap),
            operationalBitmap: try int64(v.operationalBitmap),
            subject: v.subject)
    }
}
