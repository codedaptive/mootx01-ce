import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

@Suite("ARIA v2 production memory-list snapshot provider")
struct AriaV2MemoryListProductionSnapshotProviderTests {
    @Test("projects only current bulk-exportable rows in the requested scope")
    func filtersAndProjectsCompleteSnapshot() async throws {
        let fixture = try await makeFixture()
        let authority = TestAuthorizationAuthority(states: [fixture.state, fixture.state, fixture.state])
        let provider = AriaV2MemoryListProductionSnapshotProvider(
            kit: fixture.kit, handle: fixture.handle, authorizationAuthority: authority)

        let all = try await provider.immutableAuthorizedSnapshot(
            estateID: fixture.handle.estateUUID, wing: "Memory", room: "Inbox", filter: nil,
            authorization: fixture.authorization)
        #expect(all.rows.count == 2)
        let publicRow = try #require(all.rows.first {
            $0.projection["subject"] == .string("Public subject")
        })
        #expect(publicRow.visibilityState == "bulk_exportable")
        #expect(publicRow.eligibilityState == "current")
        #expect(publicRow.ancestryNames == ["Memory", "Inbox"])
        // Every list row carries when its event happened;
        // the fixture's drawers carry their own event times, so the key is
        // required and the rest of the projection compared without it.
        #expect(publicRow.projection["event_time"] != nil)
        var publicProjection = publicRow.projection; publicProjection["event_time"] = nil
        #expect(publicProjection == [
            "fetch": fetch(memoryID: publicRow.memoryID),
            "provenance": .string("federation_aggregate"),
            "subject": .string("Public subject"),
        ])

        let debt = try await provider.immutableAuthorizedSnapshot(
            estateID: fixture.handle.estateUUID, wing: "Memory", room: "Inbox", filter: "missing_subject",
            authorization: fixture.authorization)
        #expect(debt.rows.count == 1)
        #expect(debt.rows[0].projection["event_time"] != nil)
        var debtProjection = debt.rows[0].projection; debtProjection["event_time"] = nil
        #expect(debtProjection == [
            "fetch": fetch(memoryID: debt.rows[0].memoryID),
        ])

        let elevated = try await provider.immutableAuthorizedSnapshot(
            estateID: fixture.handle.estateUUID, wing: "Memory", room: "Other", filter: nil,
            authorization: fixture.authorization)
        #expect(elevated.rows.count == 1)
        #expect(elevated.rows[0].projection["subject"] == .string("Elevated provenance control"))
    }

    @Test("exportable selects the public adjective, beyond the bulk-exportable sensitivity gate")
    func exportableFilterSelectsPublicAdjectiveOnly() async throws {
        let fixture = try await makeFixture()
        let authority = TestAuthorizationAuthority(states: [fixture.state, fixture.state, fixture.state])
        let provider = AriaV2MemoryListProductionSnapshotProvider(
            kit: fixture.kit, handle: fixture.handle, authorizationAuthority: authority)

        // Memory wing, bulk-exportable: public record, subject debt, elevated
        // control and the private-exportability record. Restricted and secret
        // provenance and restricted sensitivity fall to the bulk gate.
        // The private record has normal sensitivity, so it is bulk-exportable
        // and only the exportable selector can drop it.
        let unfiltered = try await provider.immutableAuthorizedSnapshot(
            estateID: fixture.handle.estateUUID, wing: "Memory", room: nil, filter: nil,
            authorization: fixture.authorization)
        #expect(unfiltered.rows.count == 4)
        #expect(unfiltered.rows.contains { $0.projection["subject"] == .string("Private subject") })

        let exportable = try await provider.immutableAuthorizedSnapshot(
            estateID: fixture.handle.estateUUID, wing: "Memory", room: nil, filter: "exportable",
            authorization: fixture.authorization)
        #expect(exportable.rows.count == 3)
        #expect(!exportable.rows.contains { $0.projection["subject"] == .string("Private subject") })
        #expect(exportable.rows.allSatisfy { $0.visibilityState == "bulk_exportable" })
    }

    @Test("refuses if authorization generation changes around snapshot capture")
    func refusesChangedAuthorization() async throws {
        let fixture = try await makeFixture()
        let changed = AriaV2MemoryListAuthorizationState(
            estateID: fixture.handle.estateUUID,
            callerID: fixture.authorization.callerID,
            contextID: fixture.authorization.contextID,
            policyVersion: fixture.authorization.policyVersion,
            generation: "generation-2"
        )
        let authority = TestAuthorizationAuthority(states: [fixture.state, changed, changed])
        let provider = AriaV2MemoryListProductionSnapshotProvider(
            kit: fixture.kit, handle: fixture.handle, authorizationAuthority: authority)

        await #expect(throws: AriaV2MemoryListProductionSnapshotError.authorizationChanged) {
            _ = try await provider.immutableAuthorizedSnapshot(
                estateID: fixture.handle.estateUUID, wing: "Memory", room: nil, filter: nil,
                authorization: fixture.authorization)
        }
    }

    private func makeFixture() async throws -> (
        kit: GeniusLocusKit,
        handle: EstateHandle,
        authorization: AriaV2MemoryListAuthorization,
        state: AriaV2MemoryListAuthorizationState
    ) {
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: "provider-test"), identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "public record", channel: .typed, room: "Inbox", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test-model", sourceType: .federationAggregate,
            exportability: .public_, wing: "Memory", subject: "Public subject"
        ), now: fixtureCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "subject debt", channel: .typed, room: "Inbox", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test-model", exportability: .public_, wing: "Memory"
        ), now: fixtureCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "restricted record", channel: .typed, room: "Inbox", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test-model", sensitivity: .restricted,
            exportability: .public_, wing: "Memory"
        ), now: fixtureCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "elevated provenance control", channel: .typed, room: "Other", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test-model", provenanceSensitivity: .elevated,
            exportability: .public_, wing: "Memory", subject: "Elevated provenance control"
        ), now: fixtureCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "restricted provenance hidden", channel: .typed, room: "Inbox", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test-model", provenanceSensitivity: .restricted,
            exportability: .public_, wing: "Memory", subject: "Restricted provenance hidden"
        ), now: fixtureCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "secret provenance hidden", channel: .typed, room: "Inbox", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test-model", provenanceSensitivity: .secret,
            exportability: .public_, wing: "Memory", subject: "Secret provenance hidden"
        ), now: fixtureCaptureInstant)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "private record", channel: .typed, room: "Private", latticeAnchor: .udc("004"),
            addedBy: "test", embeddingModelID: "test-model", exportability: .private_, wing: "Memory",
            subject: "Private subject"
        ), now: fixtureCaptureInstant)
        let authorization = AriaV2MemoryListAuthorization(
            callerID: "caller", contextID: "context", policyVersion: "memory-list-v1")
        let state = AriaV2MemoryListAuthorizationState(
            estateID: handle.estateUUID, callerID: authorization.callerID,
            contextID: authorization.contextID, policyVersion: authorization.policyVersion,
            generation: "generation-1")
        return (kit, handle, authorization, state)
    }

    private func fetch(memoryID: UUID) -> JSONValue {
        .object([
            "tool": .string("moot_memory_get"),
            "arguments": .object([
                "memory_id": .string(AriaV2ArgumentDecoder.canonicalUUID(memoryID)),
            ]),
        ])
    }
}

private actor TestAuthorizationAuthority: AriaV2MemoryListAuthorizationAuthority {
    private var states: [AriaV2MemoryListAuthorizationState]
    private var index = 0

    init(states: [AriaV2MemoryListAuthorizationState]) {
        self.states = states
    }

    func authorizeMemoryList(
        estateID: UUID,
        authorization: AriaV2MemoryListAuthorization
    ) async throws -> AriaV2MemoryListAuthorizationState {
        _ = (estateID, authorization)
        let position = min(index, states.count - 1)
        index += 1
        return states[position]
    }
}
