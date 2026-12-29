import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import AriaMCP
@testable import GeniusLocusKit
@testable import LocusKit
import AriaMCPTestSupport

@Suite("moot_memory_get state gate", .serialized)
struct MemoryGetStateGateTests {
    /// Guard, not fail-first: get admits active, pending, contested and accepted;
    /// superseded, decayed, expired, rejected and tombstoned return memory_not_found.
    // slow: each lifecycle state opens and seeds a fresh in-memory estate.
    @Test func memoryGetLifecycleStateGate() async throws {
        let cases: [(State, String, Bool)] = [
            (.active, "active", true), (.pending, "pending", true),
            (.contested, "contested", true), (.accepted, "accepted", true),
            (.superseded, "superseded", false), (.decayed, "decayed", false),
            (.expired, "expired", false), (.rejected, "rejected", false),
            (.tombstoned, "tombstoned", false),
        ]
        for (state, name, admitted) in cases {
            let kit = GeniusLocusKit()
            let owner = OwnerCredentials(ownerIdentifier: "memory-get-state-gate-\(name)")
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
            let handle = try await kit.open(
                storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
                now: pinnedCaptureInstant)
            defer { Task { try? await kit.close(handle) } }
            let estate = try await kit.estate(for: handle)
            let dispatcher = ToolDispatcher(kit: kit, handle: handle)
            let seed = try await kit.capture(handle, CaptureFrame(
                content: "Lifecycle state gate \(name)", channel: .typed, room: "state-gate",
                latticeAnchor: .udc("004"), addedBy: "state-gate-tests", embeddingModelID: "test-model-v1"),
                now: Date(timeIntervalSince1970: 1_700_000_000))
            var id = seed.id
            if state == .pending {
                let pending = Drawer(content: seed.content, parentNodeId: seed.parentNodeId,
                    addedBy: seed.addedBy, filedAt: seed.filedAt, embeddingModelID: seed.embeddingModelID,
                    provenance: seed.provenance,
                    adjectiveBitmap: (seed.adjectiveBitmap & ~0x3F) | Int64(State.pending.rawValue),
                    operationalBitmap: seed.operationalBitmap, udcCode: seed.udcCode)
                try await estate.store.addDrawer(pending, now: seed.filedAt)
                id = pending.id
            }
            if state == .contested || state == .rejected {
                let contest = try await dispatcher.dispatch(name: "moot_update_memory", arguments: .object([
                    "memory_id": .string(id), "mutation": .string("contest")]))
                try #require(contest.objectValue?["isError"] != .bool(true), "\(name): contest failed: \(contest)")
            }
            if state == .accepted {
                try await kit.mutate(handle, MutateFrame(rowID: id, kind: .correctTrust(.canonical)), now: pinnedCaptureInstant)
                try await kit.mutate(handle, MutateFrame(rowID: id, kind: .accept), now: pinnedCaptureInstant)
            }
            if state == .superseded || state == .rejected {
                let mutation = state == .superseded ? "supersede" : "reject"
                let result = try await dispatcher.dispatch(name: "moot_update_memory", arguments: .object([
                    "memory_id": .string(id), "mutation": .string(mutation)]))
                try #require(result.objectValue?["isError"] != .bool(true), "\(name): \(mutation) failed: \(result)")
            }
            if state == .decayed || state == .expired {
                try await estate.store.mutateState(drawerId: id, to: state,
                    via: state == .decayed ? .decay : .expire, changedBy: "test", now: pinnedCaptureInstant)
            }
            if state == .tombstoned {
                let erase = try await dispatcher.dispatch(name: "moot_erase_memory", arguments: .object([
                    "memory_id": .string(id), "confirmation": .bool(true)]))
                try #require(erase.objectValue?["isError"] != .bool(true), "\(name): erase failed: \(erase)")
                #expect(erase.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["outcome"] == .string("tombstoned"), "\(name): erase outcome")
            }
            let stored = try #require(try await estate.getDrawers(ids: [id]).first, "\(name): missing seed")
            try #require(stored.state == state, "\(name): seed is \(stored.state), expected \(state)")
            let result = try await dispatcher.dispatch(name: "moot_memory_get", arguments: .object(["memory_id": .string(id)]))
            let structured = result.objectValue?["structuredContent"]?.objectValue
            if admitted {
                #expect(result.objectValue?["isError"] != .bool(true), "\(name): expected admission, got \(result)")
                let returnedState = structured?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue?["state"]
                #expect(returnedState == .string(name), "\(name): returned state \(String(describing: returnedState))")
            } else {
                #expect(result.objectValue?["isError"] == .bool(true), "\(name): expected refusal, got \(result)")
                #expect(structured?["error"]?.objectValue?["code"] == .string("memory_not_found"), "\(name): expected memory_not_found")
            }
        }
    }
}
