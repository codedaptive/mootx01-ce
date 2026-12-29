// Integration tests (S-490): opening a GeniusLocusKit estate runs another lane's real
// stack (GeniusLocusKit composing LocusKit, SynapseKit and CorpusKit) whatever its
// storage, so a test that opens one is integration, even over InMemoryStorage. These
// two open one through dreamAuthority. The dream lower lane's other tests stay unit in
// Tests/AriaMCPTests/AriaV2DreamTests.swift.

import AriaMCPTestSupport
import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

/// Session id every admission in this file carries. It is a lowercase
/// hyphenated UUID, the shape `AriaV2Dream.mintSessionID()` produces, and it is
/// fixed so every run admits with the same value.
private let dreamTestSessionID = "0f1e2d3c-4b5a-4697-8877-665544332211"

@Suite("ARIA v2 direct dream lower lane, estate-backed receipts")
struct AriaV2DreamReceiptTests {
    @Test("completed receipt renders dreamed tunnel pairs in order")
    func completedReceiptRendersDreamedTunnelPairs() async throws {
        let service = AriaV2Dream.Service(
            authority: try await dreamAuthority(),
            lower: DreamLower(outcome: .completed(.init(
                candidatesConsidered: 0, proposalsEmitted: [],
                suppressedDuplicates: 0, belowThreshold: 0,
                contradictionsProposed: 0, contradictionCandidatesBorderline: 0,
                dreamedTunnelPairs: [
                    AriaV2Dream.DreamedTunnelPair(
                        DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")),
                    AriaV2Dream.DreamedTunnelPair(
                        DreamTunnelPair(sourceDrawerID: "c", targetDrawerID: "d")),
                ]))))
        let result = try await service.execute(arguments: .object([:]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["dreamedTunnelPairs"] == .array([
            .object(["sourceDrawerId": .string("a"), "targetDrawerId": .string("b")]),
            .object(["sourceDrawerId": .string("c"), "targetDrawerId": .string("d")]),
        ]))
        #expect(data["proposalsEmitted"] == .array([]))
    }

    @Test("completed receipt without dreamed tunnel pairs renders an empty array")
    func completedReceiptWithoutPairsRendersEmptyArray() async throws {
        let service = AriaV2Dream.Service(
            authority: try await dreamAuthority(),
            lower: DreamLower(outcome: .completed(.init(
                candidatesConsidered: 0, proposalsEmitted: [],
                suppressedDuplicates: 0, belowThreshold: 0,
                contradictionsProposed: 0, contradictionCandidatesBorderline: 0))))
        let result = try await service.execute(arguments: .object([:]))
        let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["dreamedTunnelPairs"] == .array([]))
    }

    private struct DreamAuthority: AriaV2Dream.Authority {
        let admission: AriaV2Dream.Admission

        func admit(
            requestedEstateID: UUID?,
            requestedNow: Date?
        ) async -> Result<AriaV2Dream.Admission, AriaV2Dream.Failure> {
            guard requestedEstateID == nil || requestedEstateID == admission.estateID else {
                return .failure(.refusal(.init(code: "estate_unavailable", message: "Estate unavailable.", retryable: false)))
            }
            // Propagate caller now when provided — allows tests to verify the
            // now propagates through to the admission and lower engine.
            if let requestedNow {
                let updated = AriaV2Dream.Admission(
                    estateID: admission.estateID,
                    handle: admission.handle,
                    callerBinding: admission.callerBinding,
                    authorizationGeneration: admission.authorizationGeneration,
                    now: requestedNow,
                    sessionID: admission.sessionID)
                return .success(updated)
            }
            return .success(admission)
        }

        func revalidate(_ admission: AriaV2Dream.Admission) async -> Result<Void, AriaV2Dream.Failure> {
            .success(())
        }
    }

    private struct DreamLower: AriaV2Dream.Lower {
        let result: Result<AriaV2Dream.SourceOutcome, AriaV2Dream.Failure>

        init(outcome: AriaV2Dream.SourceOutcome) { result = .success(outcome) }
        init(refusal: AriaV2OperationalRefusal) { result = .failure(.refusal(refusal)) }

        func run(
            _ admission: AriaV2Dream.Admission,
            request: AriaV2Dream.Request
        ) async -> Result<AriaV2Dream.SourceOutcome, AriaV2Dream.Failure> {
            result
        }
    }

    private func dreamAuthority() async throws -> DreamAuthority {
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: "dream-test"), identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return DreamAuthority(admission: .init(
            estateID: handle.estateUUID, handle: handle, callerBinding: "test-caller",
            authorizationGeneration: "test-generation", now: Date(timeIntervalSince1970: 1_700_000_000),
            sessionID: dreamTestSessionID))
    }
}
