// UtilityTierTests+EstateStatusMemoryCount.swift: estate_status aggregates and
// memory_count exclude restricted and tombstoned rows.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import SynapseKit
@testable import AriaMCP
import AriaMCPTestSupport

extension UtilityTierTests {

    @Test func estateStatusAggregatesExcludeRestrictedRows() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "xu-ceiling"), now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "xu-ceiling"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let hiddenWing = "Ceiling Hidden Wing"

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("Visible row with a subject."),
                "subject": .string("Visible row: carries a subject."),
                "location": .string("ceiling-tests"),
            ]))

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("Restricted row with a subject."),
                "subject": .string("Restricted row: carries a subject."),
                "location": .string("ceiling-hidden"),
                "wing": .string(hiddenWing),
                "sensitivity": .string("restricted"),
            ]))

        let frame = CaptureFrame(
            content: "Restricted row without a subject.",
            channel: .actuator,
            room: "ceiling-hidden",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "utility-tier-tests",
            embeddingModelID: "default",
            sensitivity: .restricted,
            wing: hiddenWing)
        _ = try await kit.capture(handle, frame, mode: .regular, now: Self.fixtureCaptureInstant)

        let status = try await dispatcher.dispatch(
            name: "moot_estate_status", arguments: .object([:]))
        let body = data(of: status)

        #expect(body?["subjects_eligible"] == .integer(1),
                "subjects_eligible must count only the visible row")
        #expect(body?["subjects_bearing"] == .integer(1),
                "subjects_bearing must count only the visible row")
        #expect(body?["memory_count"] == .integer(1),
                "memory_count must exclude both restricted rows")
    }

    @Test func estateStatusMemoryCountExcludesTombstonedRows() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "status-tombstone-count")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let filed = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("tombstone status control"),
                "subject": .string("tombstone status control"),
                "location": .string("status-tests"),
            ]))
        let filedID = try #require(
            filed.objectValue?["structuredContent"]?.objectValue?["data"]?
                .objectValue?["memory_id"]?.stringValue)
        let erased = try await dispatcher.dispatch(
            name: "moot_erase_memory",
            arguments: .object([
                "memory_id": .string(filedID),
                "confirmation": .bool(true),
            ]))
        #expect(erased.objectValue?["isError"] == .bool(false))
        let status = try await dispatcher.dispatch(name: "moot_estate_status", arguments: .object([:]))
        #expect(data(of: status)?["memory_count"] == .integer(0),
                "tombstoned rows must be excluded from the active memory_count")
    }
}
