// AriaV2DreamTests+Support.swift: the session id, authority, lower double and authority builder the dream tests share.
import AriaMCPTestSupport
import AriaMCPWire
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
// LocusKit declares a ProposeFrame too; the dream report carries this one.
import struct GeniusLocusKit.ProposeFrame
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

/// Session id every admission in the dream suite carries. It is a lowercase
/// hyphenated UUID, the shape `AriaV2Dream.mintSessionID()` produces, and it is
/// fixed so the audit-marker reason it must reach is known in advance.
let dreamTestSessionID = "0f1e2d3c-4b5a-4697-8877-665544332211"

extension AriaV2DreamTests {
    struct DreamAuthority: AriaV2Dream.Authority {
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

    struct DreamLower: AriaV2Dream.Lower {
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

    func dreamAuthority() async throws -> DreamAuthority {
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: "dream-test"), identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return DreamAuthority(admission: .init(
            estateID: handle.estateUUID, handle: handle, callerBinding: "test-caller",
            authorizationGeneration: "test-generation", now: Date(timeIntervalSince1970: 1_700_000_000),
            sessionID: dreamTestSessionID))
    }
}
