// SensitivityUnlockIntegrationTests+AuditEmission.swift: reads under a live grant emit sensitivityReadUnderGrant audit
// entries, through the v2 dispatch path.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
@testable import GeniusLocusKit

extension SensitivityUnlockIntegrationTests {

    @Test("a restricted search hit under a live grant emits one sensitivityReadUnderGrant audit entry")
    func restrictedSearchHitUnderGrantEmitsOneAuditEntry() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let drawer = try await seed(
            "audit-search-marker restricted content", wing: "audit-search-wing",
            sensitivity: .restricted, in: handle, kit: kit)
        let grantedAt = Date()
        let grantedAtMillis = try #require(Int64(exactly: (grantedAt.timeIntervalSince1970 * 1000).rounded(.down)))
        await dispatcher.sensitivityUnlockLedger.grantRestricted(now: grantedAt, calendar: utcCalendar)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("audit-search-marker"), "wing": .string("audit-search-wing")]))

        let firstRow = result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?
            .arrayValue?.first?.objectValue
        let firstID = try #require(firstRow?["memory_id"]?.stringValue)
        #expect(UUID(uuidString: firstID) == UUID(uuidString: drawer.id))

        let log = try await kit.auditLog(for: handle)
        let entries = log.orderedEntries.filter { $0.verb == .sensitivityReadUnderGrant }
        #expect(entries.count == 1)
        #expect(entries.first?.rowID == UUID(uuidString: drawer.id))
        #expect(entries.first?.fieldPath == "restricted")
        let entry = try #require(entries.first)
        #expect(entry.hlc.physicalTime >= grantedAtMillis)
    }

    @Test("a normal-sensitivity drawer read alongside a live grant does NOT emit a read-under-grant entry")
    func normalDrawerReadDuringLiveGrantDoesNotEmitAuditEntry() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let drawer = try await seed(
            "audit-normal-marker ordinary content", wing: "audit-normal-wing",
            sensitivity: .normal, in: handle, kit: kit)
        await dispatcher.sensitivityUnlockLedger.grantRestricted(now: Date(), calendar: utcCalendar)
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("audit-normal-marker"), "wing": .string("audit-normal-wing")]))

        let firstRow = result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?
            .arrayValue?.first?.objectValue
        let firstID = try #require(firstRow?["memory_id"]?.stringValue)
        #expect(UUID(uuidString: firstID) == UUID(uuidString: drawer.id))

        let log = try await kit.auditLog(for: handle)
        #expect(log.orderedEntries.filter { $0.verb == .sensitivityReadUnderGrant }.isEmpty,
                "a row that would be admitted regardless of any grant must not be recorded as read-under-grant")
    }

    @Test("a restricted drawer read WITHOUT a live grant does not emit a read-under-grant entry (there is nothing to read)")
    func restrictedDrawerReadWithoutGrantDoesNotEmitAuditEntry() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        try await seed(
            "audit-nogrant-marker restricted content", wing: "audit-nogrant-wing",
            sensitivity: .restricted, in: handle, kit: kit)
        _ = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("audit-nogrant-marker"), "wing": .string("audit-nogrant-wing")]))

        let log = try await kit.auditLog(for: handle)
        #expect(log.orderedEntries.filter { $0.verb == .sensitivityReadUnderGrant }.isEmpty)
    }

    @Test("v2 search and get on the real estate-backed service: a restricted read under a live grant emits a sensitivityReadUnderGrant audit entry per moot_memory_search hit and per moot_memory_get depth")
    func v2SearchAndGetEmitReadUnderGrantAuditEntriesOnTheRealEstateBackedService() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "unlock-owner-v2")
        let handle = try await openEstate(in: kit, owner: owner)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        await dispatcher.sensitivityUnlockLedger.grantRestricted(now: Date(), calendar: utcCalendar)

        let searchDrawer = try await seed(
            "v2-audit-search-marker restricted content", wing: "audit-search-wing",
            sensitivity: .restricted, in: handle, kit: kit)
        _ = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string("v2-audit-search-marker"), "wing": .string("audit-search-wing")]))

        let getDrawer = try await seed(
            "v2-audit-get-marker restricted content", wing: "audit-get-wing",
            sensitivity: .restricted, in: handle, kit: kit)
        for depth in ["subject", "distilled", "skim", "full"] {
            let result = try await dispatcher.dispatch(
                name: "moot_memory_get",
                arguments: .object(["memory_id": .string(getDrawer.id), "depth": .string(depth)]))
            #expect(!isError(result), "depth:\(depth) must find the drawer under a live grant")
        }

        let log = try await kit.auditLog(for: handle)
        let entries = log.orderedEntries.filter { $0.verb == .sensitivityReadUnderGrant }
        let searchEntries = entries.filter { $0.rowID == UUID(uuidString: searchDrawer.id) }
        let getEntries = entries.filter { $0.rowID == UUID(uuidString: getDrawer.id) }
        #expect(searchEntries.count == 1,
            "one v2 moot_memory_search hit on a restricted row under grant must emit exactly one audit entry")
        #expect(searchEntries.first?.fieldPath == "restricted")
        #expect(getEntries.count == 4,
            "four v2 moot_memory_get depth calls on the same restricted row must each independently emit an audit entry")
        for entry in getEntries {
            #expect(entry.fieldPath == "restricted")
        }
    }
}
