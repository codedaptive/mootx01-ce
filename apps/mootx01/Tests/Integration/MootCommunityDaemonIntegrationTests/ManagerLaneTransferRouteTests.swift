// Pins that the manager lane routes moot_community_transfer_job_status to the transfer
// coordinator when one is wired, and answers failed{daemon-blocked} when none is. Integration:
// a real temporary directory and an in-memory estate, through the shipped
// ManagerLaneAriaBackend and dispatcher.
import AriaMCP
import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import MootCommunityDaemon
import ServingLib

@Suite("Manager lane transfer route")
struct ManagerLaneTransferRouteTests {
    @Test func routesJobStatusToTransferCoordinator() async throws {
        let layout = FileManager.default.temporaryDirectory
            .appendingPathComponent("manager-transfer-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: layout, withIntermediateDirectories: true)
        defer {
            do { try FileManager.default.removeItem(at: layout) }
            catch { Issue.record("Could not remove transfer fixture: \(error)") }
        }

        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "manager-transfer-\(UUID())")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await Estate.create(storage: storage, owner: owner, now: testNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: testNow)
        let state = CommunityProviderState(instanceIdentifier: UUID(), estateIdentifier: UUID())
        let coordinator = CommunityTransferCoordinator(layoutURL: layout, kit: kit, handle: handle)
        let withTransfer = CommunityContractDispatch(
            state: state, lifecycle: nil, capture: nil, review: nil, obsidian: nil, transfer: coordinator)
        let withoutTransfer = CommunityContractDispatch(state: state)
        let auth = try managerLaneTestAuthenticator()
        let capability = try await auth.managerLaneCapability()
        let identity = await auth.identity
        let request = JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
            "name": .string("moot_community_transfer_job_status"),
            "arguments": .object(["jobID": .string("unknown-job")]),
        ]))

        for (dispatch, expectedOutcome, expectedReason) in [
            (withTransfer, "notFound", Optional<String>.none),
            (withoutTransfer, "failed", Optional("daemon-blocked")),
        ] {
            let dispatcher = ARIA_MCPDispatcher(
                info: .init(name: "manager-transfer-test", version: "1.1.0"),
                communityHandler: dispatch).managerLane(capability, foregroundGate: kit.foregroundGate)
            #expect(dispatcher.firstPartyIdentity == identity)
            let backend = ManagerLaneAriaBackend(managerLane: dispatcher, estateKit: kit, estateHosts: [])
            let response = try #require(await backend.handle(request))
            guard case .result(let result) = response.payload else {
                Issue.record("Expected a tools/call result, got \(response.payload)")
                continue
            }
            let structured = try #require(result.objectValue?["structuredContent"]?.objectValue)
            #expect(structured["outcome"]?.stringValue == expectedOutcome)
            if let expectedReason {
                #expect(structured["reason"]?.stringValue == expectedReason)
            }
        }
    }
}
