// TunnelLifecycleUndeclaredRawTests.swift
// One suite, one behaviour (undeclared tunnel lifecycle raws 4-7 read as withdrawn), 287 lines: stays whole under the small-files rule (tests under 300).
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

/// LOCUSKIT_SPEC § B-8c: a tunnel whose lifecycle bits 3–5 hold an undeclared
/// raw value (4–7) decodes to `.withdrawn`. It never decodes to `.active`, no read
/// or write path throws because of the raw, and the stored bitmap is never rewritten.
///
/// The vectors are shared with the Rust port (`rust/tests/tunnel_lifecycle_undeclared_raw.rs`),
/// so a difference between the two ports is a conformance failure.
@Suite("TunnelLifecycleUndeclaredRawTests", .scratchDirectory)
struct TunnelLifecycleUndeclaredRawTests {

    /// The two storage backends that every store-level check runs against.
    enum Backend: CaseIterable {
        case sqlite
        case inMemory
    }

    /// A lifecycle raw in bits 3–5 and the case it must decode to. Raws 0–3 are
    /// declared; raws 4–7 are undeclared and must decode to `.withdrawn`.
    static let vectors: [(raw: Int, expected: TunnelLifecycle)] = [
        (0, .active), (1, .proposed), (2, .superseded), (3, .withdrawn),
        (4, .withdrawn), (5, .withdrawn), (6, .withdrawn), (7, .withdrawn),
    ]

    /// The lifecycle raws outside the declared 0–3 range.
    static let undeclaredRaws = [4, 5, 6, 7]

    static let base = Date(timeIntervalSince1970: 1_700_000_000)

    /// A tunnel whose bits 3–5 hold `raw`. Every other bitmap field is zero, so the
    /// tunnel carries no retired, endorsed or contested flag.
    static func tunnel(
        id: String, raw: Int, kind: TunnelKind = .references,
        source: String? = nil, target: String? = nil
    ) -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: source,
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: target,
            label: "edge-\(id)", kind: kind,
            operationalBitmap: Int64(raw << 3),
            addedBy: "test", filedAt: base
        )
    }

    /// A fresh storage for one backend. The SQLite file lives in the scratch scope,
    /// and the in-memory backend holds nothing beyond the test case.
    static func makeStorage(_ backend: Backend) -> any Storage {
        switch backend {
        case .sqlite:
            return TestStorage.sqlite(TestStorage.tempURL())
        case .inMemory:
            return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        }
    }

    /// Two drawers in one room of a root → Wing → Room tree, on the given backend.
    struct Fixture {
        let store: DrawerStore
        let source: Drawer
        let target: Drawer
    }

    static func makeFixture(_ backend: Backend) async throws -> Fixture {
        let storage = makeStorage(backend)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let store = try await DrawerStore(storage: storage, now: now)
        let nodes = NodeStore(storage: storage)
        let root = try await nodes.createRoot(displayName: "Estate", now: now)
        let wing = try await nodes.createNode(displayName: "Wing", parentId: root.id, now: now)
        let room = try await nodes.createNode(displayName: "Room", parentId: wing.id, now: now)
        let source = Drawer(
            id: TestStorage.tid("lifecycle-raw-source"), content: "source evidence",
            parentNodeId: room.id.uuidString, addedBy: "test", filedAt: now,
            embeddingModelID: "test-model")
        let target = Drawer(
            id: TestStorage.tid("lifecycle-raw-target"), content: "target evidence",
            parentNodeId: room.id.uuidString, addedBy: "test", filedAt: now,
            embeddingModelID: "test-model")
        try await store.addDrawer(source, now: now)
        try await store.addDrawer(target, now: now)
        return Fixture(store: store, source: source, target: target)
    }

    /// The filing request for the pair, built from the fresh rows. `declinePolicy`
    /// defaults to never suppressing.
    static func request(
        source: Drawer, target: Drawer,
        declinePolicy: @escaping @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool = { _, _, _ in false }
    ) throws -> AtomicConflictProposalRequest {
        try S241Fixture.request(source: source, target: target, decline: declinePolicy)
    }

    /// Records the withdrawal history the filer hands to the decline policy, so a test
    /// can read what the policy received. The lock makes it safe to capture in the
    /// policy's `@Sendable` closure.
    final class HistoryRecorder: @unchecked Sendable {
        private let lock = NSLock()
        private var calls: [[(tier: UInt8?, label: String)]] = []

        func record(_ history: [(tier: UInt8?, label: String)]) {
            lock.lock()
            defer { lock.unlock() }
            calls.append(history)
        }

        var recorded: [[(tier: UInt8?, label: String)]] {
            lock.lock()
            defer { lock.unlock() }
            return calls
        }
    }

    /// The outcome named as the Rust port names it, so both ports' failure lines read alike.
    static func describe(_ outcome: AtomicConflictProposalOutcome) -> String {
        switch outcome {
        case .created:
            return "created"
        case .existing:
            return "existing"
        case .settled:
            return "settled"
        case .stale:
            return "stale"
        }
    }

    /// LOCUSKIT_SPEC § B-8c decode vector: raws 0–3 decode to their declared case, and raws 4–7 decode
    /// to `.withdrawn`. Decoding leaves the stored bitmap as it was.
    @Test("lifecycle decodes raws 0-3 to their case and undeclared raws 4-7 to withdrawn")
    func lifecycleDecodesUndeclaredRawsFourThroughSevenAsWithdrawn() {
        for vector in Self.vectors {
            let edge = Self.tunnel(id: "decode-\(vector.raw)", raw: vector.raw)
            #expect(edge.lifecycle == vector.expected,
                    "raw \(vector.raw) must decode to \(vector.expected), got \(edge.lifecycle)")
            #expect(edge.operationalBitmap == Int64(vector.raw << 3),
                    "decoding raw \(vector.raw) must leave the bitmap unchanged")
        }
    }

    /// The active-edge readers return only the declared active edge. `allActiveTunnels`,
    /// `activeTunnelsFrom`, `activeTunnelsTo` and `activeTunnels(kinds:touching:direction:)`
    /// all omit the undeclared-raw edges, and none of them throws. Runs on both backends.
    @Test("active-edge view and traversal exclude undeclared lifecycle raws")
    func activeEdgeViewExcludesUndeclaredLifecycleRaws() async throws {
        for backend in Backend.allCases {
            let store = try await DrawerStore(storage: Self.makeStorage(backend), now: Self.base)
            try await store.addTunnel(Self.tunnel(id: "active-0", raw: 0, source: "d-hub", target: "d-x-0"))
            for raw in Self.undeclaredRaws {
                try await store.addTunnel(
                    Self.tunnel(id: "raw-\(raw)", raw: raw, source: "d-hub", target: "d-x-\(raw)"))
            }

            #expect(try await store.allActiveTunnels().map(\.id) == ["active-0"],
                    "\(backend): allActiveTunnels must return only the active edge")
            #expect(try await store.activeTunnelsFrom(drawerId: "d-hub").map(\.id) == ["active-0"],
                    "\(backend): activeTunnelsFrom must return only the active edge")
            #expect(try await store.activeTunnelsTo(drawerId: "d-x-5").isEmpty,
                    "\(backend): activeTunnelsTo must omit the raw-5 edge")
            #expect(try await store.activeTunnels(
                        kinds: [.references], touching: ["d-hub"], direction: .both).map(\.id) == ["active-0"],
                    "\(backend): activeTunnels(kinds:touching:direction:) must omit the undeclared-raw edges")
        }
    }

    /// Atomic filing replays a stored contradiction by its replay label. A replay whose
    /// lifecycle is withdrawn (raw 3) or undeclared (raws 4–7) settles, and no
    /// replacement is filed. Runs on both backends.
    @Test("atomic replay of an undeclared lifecycle raw settles without filing")
    func atomicReplayOfUndeclaredLifecycleRawSettles() async throws {
        for backend in Backend.allCases {
            for raw in [3] + Self.undeclaredRaws {
                let fixture = try await Self.makeFixture(backend)
                let selected = try Self.request(source: fixture.source, target: fixture.target)
                let replay = Tunnel(
                    id: UUID().uuidString,
                    sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: fixture.source.id,
                    targetWing: "Wing", targetRoom: "Room", targetDrawerId: fixture.target.id,
                    label: S241Fixture.stored(selected.label, replay: selected.replayIdentity), kind: .contradicts,
                    operationalBitmap: Int64(raw << 3),
                    addedBy: "test", filedAt: Self.base
                )
                try await fixture.store.addTunnel(replay)

                let outcome = try await fixture.store.fileAtomicConflictProposal(selected, now: Self.base.addingTimeInterval(1))
                #expect(Self.describe(outcome) == "settled",
                        "\(backend) raw \(raw): replay must settle, got \(Self.describe(outcome))")
                #expect(try await fixture.store.allTunnels().filter { $0.kind == .contradicts }.count == 1,
                        "\(backend) raw \(raw): no replacement contradiction may be filed")
            }
        }
    }

    /// A stored contradiction on the selected pair whose label does not carry the replay
    /// marker for this selection is not a replay match. At lifecycle raw 3 or an undeclared
    /// raw (4–7) it reads as withdrawn, so it joins the withdrawal history that the filer
    /// hands to the decline policy, tier 1 for the `dcp: ` prefix. A policy that does not
    /// suppress leaves the outcome `created`, never `existing`, and the policy receives the
    /// tunnel's label. A policy that suppresses on that label settles. Runs on both backends.
    @Test("atomic filing treats a non-replay undeclared lifecycle raw as withdrawal history")
    func atomicFilingTreatsNonReplayUndeclaredLifecycleRawAsWithdrawalHistory() async throws {
        let declineLabel = "dcp: earlier declined contradiction"
        for backend in Backend.allCases {
            for raw in [3] + Self.undeclaredRaws {
                // A policy that does not suppress: the outcome is `created`, and the
                // policy has been handed the withdrawn tunnel's label at tier 1.
                let observing = try await Self.makeFixture(backend)
                let recorder = HistoryRecorder()
                let observed = try Self.request(
                    source: observing.source, target: observing.target,
                    declinePolicy: { _, _, history in
                        recorder.record(history)
                        return false
                    })
                try await observing.store.addTunnel(Self.nonReplayContradiction(
                    source: observing.source, target: observing.target, raw: raw, label: declineLabel))

                let created = try await observing.store.fileAtomicConflictProposal(observed, now: Self.base.addingTimeInterval(1))
                #expect(Self.describe(created) == "created",
                        "\(backend) raw \(raw): a non-replay withdrawn tunnel must not replay as existing, got \(Self.describe(created))")
                let received = recorder.recorded
                #expect(received.count == 1,
                        "\(backend) raw \(raw): the policy must be consulted once, was consulted \(received.count) times")
                #expect(received.first?.contains { $0.tier == 1 && $0.label == declineLabel } == true,
                        "\(backend) raw \(raw): the policy must receive the tunnel's label at tier 1, got \(String(describing: received.first))")

                // A policy that suppresses on that label settles the pair.
                let suppressing = try await Self.makeFixture(backend)
                let settledRequest = try Self.request(
                    source: suppressing.source, target: suppressing.target,
                    declinePolicy: { _, _, history in history.contains { $0.tier == 1 && $0.label == declineLabel } })
                try await suppressing.store.addTunnel(Self.nonReplayContradiction(
                    source: suppressing.source, target: suppressing.target, raw: raw, label: declineLabel))

                let settled = try await suppressing.store.fileAtomicConflictProposal(settledRequest, now: Self.base.addingTimeInterval(1))
                #expect(Self.describe(settled) == "settled",
                        "\(backend) raw \(raw): a suppressing policy must settle, got \(Self.describe(settled))")
                #expect(try await suppressing.store.allTunnels().filter { $0.kind == .contradicts }.count == 1,
                        "\(backend) raw \(raw): no replacement contradiction may be filed")
            }
        }
    }

    /// A contradiction on the pair at lifecycle `raw` whose label is `label`.
    static func nonReplayContradiction(source: Drawer, target: Drawer, raw: Int, label: String) -> Tunnel {
        Tunnel(
            id: UUID().uuidString,
            sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: source.id,
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: target.id,
            label: label, kind: .contradicts,
            operationalBitmap: Int64(raw << 3),
            addedBy: "test", filedAt: base
        )
    }

    /// `respondToTunnel` accepts only a `.proposed` tunnel. For an undeclared raw (4–7)
    /// the tunnel decodes to `.withdrawn`, so the call throws `invalidContent`, and the
    /// stored bitmap still carries the raw bits afterwards. Runs on both backends.
    @Test("respondToTunnel refuses an undeclared lifecycle raw and leaves its bitmap unchanged")
    func respondToTunnelGuardRefusesUndeclaredLifecycleRaw() async throws {
        for backend in Backend.allCases {
            let store = try await DrawerStore(storage: Self.makeStorage(backend), now: Self.base)
            for raw in Self.undeclaredRaws {
                let id = "guard-\(raw)"
                try await store.addTunnel(Self.tunnel(id: id, raw: raw))
                do {
                    try await store.respondToTunnel(
                        id: id, accept: true, changedBy: "test", reason: nil, now: Self.base)
                    Issue.record("\(backend) raw \(raw): respondToTunnel must refuse a non-proposed tunnel")
                } catch LocusKitError.invalidContent(_) {
                    // Expected: only a proposed tunnel is reviewable.
                } catch {
                    Issue.record("\(backend) raw \(raw): expected invalidContent, got \(error)")
                }
                let stored = try await store.allTunnels().first { $0.id == id }
                #expect(stored?.operationalBitmap == Int64(raw << 3),
                        "\(backend) raw \(raw): the refused review must leave the stored bitmap unchanged")
            }
        }
    }
}
