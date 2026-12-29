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

@Suite("Utility tier — subject-debt counter + catalogue tiers", .serialized)
struct UtilityTierTests {

    @Test func estateStatusCarriesSubjectDebtAndDiagnosticFields() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "status-fields"), now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "status-fields"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.fixtureCaptureInstant)
        defer { Task { try? await kit.close(handle) } }
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        _ = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("a memory that carries a subject"),
                "subject": .string("carries a subject"),
                "location": .string("study"),
            ]))
        let subjectless = CaptureFrame(
            content: "an imported memory without a subject",
            channel: .actuator,
            room: "study",
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "utility-tier-tests",
            embeddingModelID: "default",
            wing: LocusKit.defaultWingName)
        _ = try await kit.capture(handle, subjectless, mode: .regular, now: Self.fixtureCaptureInstant)

        let result = try await dispatcher.dispatch(
            name: "moot_estate_status", arguments: .object([:]))
        let data = try #require(
            result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)

        #expect(data["subjects_eligible"]?.integerValue == 2,
                "both non-empty memories are eligible for a subject")
        #expect(data["subjects_bearing"]?.integerValue == 1,
                "only the boundary-filed memory carries one, so debt is one")
        #expect(data["memory_count"]?.integerValue == 2,
                "the sensitivity ceiling drops no row when none is restricted")
        #expect(data["sync_state"]?.stringValue != nil)
        if let traces = data["recall_trace_count"] {
            #expect(traces.integerValue != nil)
        }
    }
}
