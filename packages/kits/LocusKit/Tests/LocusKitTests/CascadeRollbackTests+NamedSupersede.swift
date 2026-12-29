import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension CascadeRollbackTests {
    func namedFrame(_ prior: String, lineage: UUID? = nil) -> CaptureFrame {
        var result = frame("named successor metadata", lineage: lineage)
        result.priorID = prior
        result.subject = "Named successor subject."
        result.eventTime = Date(timeIntervalSince1970: 1_700_000_000)
        result.captureDate = Date(timeIntervalSince1970: 1_700_000_100)
        result.featureFlags = [.hasLinks]
        result.exportability = .public_
        return result
    }

    private func namedSuccess(_ backend: String, state: State, matching: Bool = false,
                              batch: Bool = false) async throws {
        let base = storage(backend)
        let estate = try await Estate.create(storage: base, owner: OwnerCredentials(ownerIdentifier: "cascade-owner"),
                                             now: TestInstant.now)
        let old = try await estate.capture(frame("named predecessor", lineage: UUID()), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await setState(state, drawer: old, storage: base)
        let input = namedFrame(old.id, lineage: matching ? old.lineageID : nil)
        let beforeAudit = try await base.auditLog.count()
        let successor: Drawer
        if batch {
            let result = try await estate.captureBatch([input], now: Date(timeIntervalSince1970: 1_700_000_000))
            #expect(result.count == 1)
            successor = try #require(result.first)
        } else {
            successor = try await estate.capture(input, now: Date(timeIntervalSince1970: 1_700_000_000))
        }
        let reloaded = try #require(try await estate._peekDrawer(id: successor.id))
        if backend == "SQLite" {
            // SQLite timestamp TEXT has canonical millisecond precision. Compare
            // every serialized field at that precision without changing the
            // streaming capture clock or discarding any lineage/metadata checks.
            let encoder = JSONEncoder()
            encoder.outputFormatting = .sortedKeys
            encoder.dateEncodingStrategy = .custom { date, encoder in
                var value = encoder.singleValueContainer()
                try value.encode(ISO8601.string(from: date))
            }
            #expect(try encoder.encode(successor) == encoder.encode(reloaded))
        } else {
            #expect(successor == reloaded)
        }
        #expect(successor.lineageID == old.lineageID)
        #expect(successor.content == input.content)
        #expect(successor.subject == input.subject)
        #expect(successor.eventTime == input.eventTime)
        #expect(successor.addedBy == input.addedBy)
        #expect(successor.embeddingModelID == input.embeddingModelID)
        #expect(successor.operationalBitmap & DrawerFeatureFlags.hasLinks.rawValue != 0)
        if batch { #expect(successor.filedAt == input.captureDate) }
        #expect(try #require(try await estate._peekDrawer(id: old.id)).state == .superseded)
        let tunnels = try await estate.allTunnels().filter { $0.kind == .supersedes }
        #expect(tunnels.count == 1)
        let tunnel = try #require(tunnels.first)
        #expect(tunnel.sourceDrawerId == successor.id)
        #expect(tunnel.targetDrawerId == old.id)
        let predecessorEvents = try await estate.auditEventsForRow(try #require(UUID(uuidString: old.id)))
        #expect(predecessorEvents.filter { $0.verb == "supersede" }.count == 1)
        #expect(predecessorEvents.allSatisfy { $0.verb != "withdraw" })
        let successorEvents = try await estate.auditEventsForRow(try #require(UUID(uuidString: successor.id)))
        #expect(successorEvents.count == 1)
        #expect(successorEvents.first?.verb == "capture")
        #expect(try await base.auditLog.count() == beforeAudit + 2)
    }

    @Test("capture_named_active_supersedes", arguments: ["InMemory", "SQLite"])
    func capture_named_active_supersedes(_ backend: String) async throws {
        try await namedSuccess(backend, state: .active)
    }
    @Test("capture_named_contested_supersedes", arguments: ["InMemory", "SQLite"])
    func capture_named_contested_supersedes(_ backend: String) async throws {
        try await namedSuccess(backend, state: .contested)
    }
    @Test("capture_named_accepted_supersedes", arguments: ["InMemory", "SQLite"])
    func capture_named_accepted_supersedes(_ backend: String) async throws {
        try await namedSuccess(backend, state: .accepted)
    }
    @Test("capture_named_matching_lineage_supersedes", arguments: ["InMemory", "SQLite"])
    func capture_named_matching_lineage_supersedes(_ backend: String) async throws {
        try await namedSuccess(backend, state: .active, matching: true)
    }
    @Test("capture_batch_named_predecessor_supersedes", arguments: ["InMemory", "SQLite"])
    func capture_batch_named_predecessor_supersedes(_ backend: String) async throws {
        try await namedSuccess(backend, state: .accepted, batch: true)
    }
}
