// VectorRunner.swift
// The actor that replays one LocusKit vector case against a fresh estate.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// MARK: - Vector replay actor
//
// Each case runs in a fresh actor instance so state is bounded to the
// case. The actor owns a temporary SQLite-backed DrawerStore, built with the
// minimal store init here instead of the TestStorage helpers (see the local
// storage builders at the end of this file).

actor VectorRunner {
    private var estate: Estate?
    private var store: DrawerStore?
    private var capturedDrawers: [Drawer] = []

    /// Run one case: open a fresh Estate, fire each op in order,
    /// pop a matching observation from the head of the expected
    /// list and assert.
    func run(case c: VectorCase, primitive: String) async throws {
        try await openFreshEstate()
        var pendingObs = c.expected_output.observations
        for op in c.inputs.ops {
            try await execute(op: op, pendingObs: &pendingObs, caseID: c.id)
        }
        let leftover = pendingObs.count
        let summary = "case \(c.id): \(leftover) observations not consumed (primitive=\(primitive))"
        #expect(pendingObs.isEmpty, Comment(rawValue: summary))
    }

    private func openFreshEstate() async throws {
        let url = LocusKitVectorsTests_tempURL()
        let storage = try LocusKitVectorsTests_sqlite(url: url)
        let owner = OwnerCredentials(ownerIdentifier: "owner")
        self.estate = try await Estate.create(storage: storage, owner: owner, now: TestInstant.now)
        self.store = try await DrawerStore(storage: storage, now: TestInstant.now)
    }

    private func execute(op: Op,
                         pendingObs: inout [Observation],
                         caseID: String) async throws {
        guard let estate = estate, let store = store else {
            Issue.record("case \(caseID): estate/store nil")
            return
        }
        switch op {
        case .capture(let content, let room, let udc, let addedBy, let embed):
            let frame = CaptureFrame(
                content: content, channel: .typed, room: room,
                latticeAnchor: .udc(udc), addedBy: addedBy,
                embeddingModelID: embed)
            let drawer = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000 + Double(capturedDrawers.count)))
            capturedDrawers.append(drawer)
            consumeCaptured(&pendingObs, drawer: drawer, caseID: caseID)
        case .peek(let idx):
            let rowID = capturedDrawers[idx].id
            let found = try await estate._peekDrawer(id: rowID)
            consumePeeked(&pendingObs, found: found, caseID: caseID)
        case .withdraw(let idx, let reason):
            let rowID = capturedDrawers[idx].id
            try await estate.withdraw(rowID: rowID, reason: reason, now: TestInstant.now)
            consumeWithdrew(&pendingObs, caseID: caseID)
        case .recallAll(let room):
            // `.unconfirmed` keeps the vector fixture focused on rows
            // produced by bare `capture`, whose provenance remains 0.
            // `.full` hydration is required because the vector observations
            // check `expectFirstContent` — this predicate uses a projected
            // scan at `.structured`, which emits empty content. Tie-body reads
            // supply sort keys, not emitted content.
            let frame = RecallFrame(
                filterChain: [.inRoom(room), .currentlyBelieve, .unconfirmed],
                hydrationLevel: .full)
            let stream = await estate.recall(frame, now: TestInstant.now)
            var rows: [Drawer] = []
            for await page in stream { rows.append(contentsOf: page.rows) }
            consumeRecalled(&pendingObs, rows: rows, caseID: caseID)
        case .recallPaged(let room, let pageSize):
            // `.full` hydration: same reason as recallAll above — vector
            // observations check `expectContents` so content must be loaded.
            let frame = RecallFrame(
                filterChain: [.inRoom(room), .currentlyBelieve, .unconfirmed],
                hydrationLevel: .full,
                limit: pageSize)
            let stream = await estate.recall(frame, now: TestInstant.now)
            var rows: [Drawer] = []
            for await page in stream { rows.append(contentsOf: page.rows) }
            consumeRecallPaged(&pendingObs, rows: rows, caseID: caseID)
        case .addTunnel(let id, let sw, let sr, let tw, let tr, let label, let addedBy, let epoch):
            let t = Tunnel(
                id: id,
                sourceWing: sw, sourceRoom: sr,
                targetWing: tw, targetRoom: tr,
                label: label,
                addedBy: addedBy, filedAt: Date(timeIntervalSince1970: epoch))
            try await store.addTunnel(t)
            consumeTunnelAdded(&pendingObs, id: id, caseID: caseID)
        case .tunnelsFromRoom(let sw, let sr):
            let result = try await store.tunnelsFrom(wing: sw, room: sr)
            consumeTraversed(&pendingObs, ids: result.map { $0.id }, caseID: caseID)
        case .tunnelsFromWing(let sw):
            let result = try await store.tunnelsFrom(wing: sw)
            consumeTraversed(&pendingObs, ids: result.map { $0.id }, caseID: caseID)
        case .tunnelsToWing(let tw):
            let result = try await store.tunnelsTo(wing: tw)
            consumeTraversed(&pendingObs, ids: result.map { $0.id }, caseID: caseID)
        case .addKGFact(let id, let subject, let predicate, let object, let drawerIdx, let epoch):
            let drawerID = capturedDrawers[drawerIdx].id
            let fact = KGFact(
                id: id,
                subject: subject, predicate: predicate, object: object,
                sourceDrawerID: drawerID,
                filedAt: Date(timeIntervalSince1970: epoch))
            try await store.addKGFact(fact)
            consumeKGFactAdded(&pendingObs, id: id, caseID: caseID)
        case .kgFactsForDrawer(let drawerIdx):
            let drawerID = capturedDrawers[drawerIdx].id
            let result = try await store.kgFacts(forDrawerID: drawerID)
            consumeKGFactList(&pendingObs, ids: result.map { $0.id }, caseID: caseID)
        }
    }
}

// MARK: - Local storage builders
//
// The TestStorage helpers in the suite are typed against SQLiteStorage;
// importing them here would couple the runner to the rest of the suite.

/// A fresh temp URL inside `TestScratch.directory`. UUID in the name
/// keeps parallel test runs isolated.
private func LocusKitVectorsTests_tempURL() -> URL {
    let name = "locuskit-vectors-\(UUID().uuidString).sqlite"
    return TestScratch.directory
        .appendingPathComponent(name)
}

/// SQLiteStorage over the given URL. Reuses the
/// `EstateConfiguration` shape the rest of the suite uses.
private func LocusKitVectorsTests_sqlite(url: URL) throws -> SQLiteStorage {
    let config = EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url)
    )
    return try SQLiteStorage(configuration: config)
}
