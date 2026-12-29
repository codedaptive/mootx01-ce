import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
@testable import GeniusLocusKit
import LocusKit
import SubstrateTypes
import ServingLib

/// Unit tests of the user-only accept guard: each refusal returns before any
/// kit call, so the unopened kit is never reached. A trusted accept goes on to
/// the storage read, so its pass-through is proved at zone integration level by
/// `trustedUserAcceptOfProposal_isAccepted_recordsOne`.
@Suite struct AriaV2MemoryMutationsUserOnlyTests {
    @Test func userOnlyDereference_refusedAccept_recordsNone() async throws {
        let ledger = UserOnlyDereferenceLedger()
        let service = try makeService(
            callerID: "authenticated-model", serverIdentity: "aria-mcp-server", usageLedger: ledger)
        await assertAcceptRefusal(service)
        #expect(await ledger.dereferenced == [])
    }

    @Test func agentAcceptIsRefused() async throws {
        try await expectAcceptRefused(callerID: "authenticated-model", serverIdentity: "aria-mcp-server")
    }

    @Test func blankCallerWithNonUserServerIsRefused() async throws {
        try await expectAcceptRefused(callerID: "", serverIdentity: "aria-mcp-server")
    }

    @Test func firstPartySessionAcceptIsRefused() async throws {
        try await expectAcceptRefused(callerID: "first-party:session-1", serverIdentity: "aria-mcp-server")
    }

    private func expectAcceptRefused(callerID: String, serverIdentity: String) async throws {
        let service = try makeService(callerID: callerID, serverIdentity: serverIdentity)
        await assertAcceptRefusal(service)
    }

    private func assertAcceptRefusal(_ service: AriaV2MemoryMutations) async {
        let message = "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'."
        do {
            let result = try await service.update(arguments: arguments("accept"))
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"] == .string(message))
            #expect(result.objectValue?["structuredContent"]?.objectValue?["error"] == .object([
                "code": .string("invalid_argument"), "message": .string(message), "retryable": .bool(false),
                "data": .object([
                    "code": .string("invalid_argument"), "path": .string("$.mutation"), "message": .string(message),
                ]),
            ]))
        } catch {
            Issue.record("Expected a refusal envelope, got thrown error: \(error)")
        }
    }

    private func arguments(_ mutation: String) -> JSONValue {
        .object([
            "memory_id": .string("11111111-2222-4333-8444-555555555555"),
            "mutation": .string(mutation),
        ])
    }

    private func makeService(
        callerID: String, serverIdentity: String,
        usageLedger: any AriaV2MemoryUsageLedger = AriaV2NoopMemoryUsageLedger()
    ) throws -> AriaV2MemoryMutations {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let handle = try EstateHandle(manifest: ManifestValues(
            manifestVersion: "1", schemaVersion: "1", estateUUID: "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            estateName: "test", ownerIdentifier: "test", latticeCitation: "test",
            frameworkProfile: "test", frameworkProfileDefinition: "{}",
            zoomWindowLow: 0, zoomWindowHigh: 1, accessPosture: 0,
            provenanceDefaults: 0, activeStorageMode: 0, tablesPresent: "",
            createdAt: now, lastModified: now, bitmapLayoutVersion: "1", provenanceBitmapVersion: "1",
            federationGroupID: nil, miningPatternsHash: nil, tinyModelID: nil,
            tinyModelTrainingCorpusSize: nil, operationalBitmapLayouts: nil))
        return AriaV2MemoryMutations(
            kit: GeniusLocusKit(), handle: handle,
            context: AriaV2MemoryOperationContext(
                estateID: handle.estateUUID, callerID: callerID, serverIdentity: serverIdentity,
                now: { now }, usageLedger: usageLedger))
    }
}

private actor UserOnlyDereferenceLedger: AriaV2MemoryUsageLedger {
    private(set) var dereferenced: [[UUID]] = []

    func recordSurfaced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {}

    func recordDereferenced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {
        dereferenced.append(memoryIDs)
    }
}
