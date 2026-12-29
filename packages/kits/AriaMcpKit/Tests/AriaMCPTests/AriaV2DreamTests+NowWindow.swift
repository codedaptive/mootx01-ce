// AriaV2DreamTests+NowWindow.swift: the 24-hour window on a caller's now: refused far future, propagated inside the window.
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
import ServingLib
import Testing
@testable import AriaMCP

extension AriaV2DreamTests {
    /// Authority that enforces the 24-hour future ceiling on a caller-proposed
    /// `now`, exactly as `DispatcherV2DreamAuthority` does in production.
    private struct CeilingAuthority: AriaV2Dream.Authority {
        let admission: AriaV2Dream.Admission
        let wallNow: Date

        func admit(
            requestedEstateID: UUID?,
            requestedNow: Date?
        ) async -> Result<AriaV2Dream.Admission, AriaV2Dream.Failure> {
            if let proposed = requestedNow {
                let ceiling = wallNow.addingTimeInterval(24 * 3600)
                guard proposed <= ceiling else {
                    return .failure(.invalidArgument(
                        "Argument 'now' must not be more than 24 hours in the future."))
                }
                let updated = AriaV2Dream.Admission(
                    estateID: admission.estateID,
                    handle: admission.handle,
                    callerBinding: admission.callerBinding,
                    authorizationGeneration: admission.authorizationGeneration,
                    now: proposed,
                    sessionID: admission.sessionID)
                return .success(updated)
            }
            return .success(admission)
        }

        func revalidate(_ admission: AriaV2Dream.Admission) async -> Result<Void, AriaV2Dream.Failure> {
            .success(())
        }
    }

    @Test("now more than 24 hours in the future is refused as -32602 and never reaches lower engine")
    func nowFarFutureRefused() async throws {
        let wallNow = Date(timeIntervalSince1970: 1_700_000_000)
        let auth = try await dreamCeilingAuthority(wallNow: wallNow)
        // DreamLower counts how many times it is called; zero calls proves the
        // destructive path was never reached.
        let lower = CountingLower()
        let service = AriaV2Dream.Service(authority: auth, lower: lower)
        let farFuture = wallNow.addingTimeInterval(25 * 3600)
        let fmt = ISO8601DateFormatter()
        await #expect(throws: JSONRPCError.self) {
            _ = try await service.execute(arguments: .object([
                "now": .string(fmt.string(from: farFuture)),
            ]))
        }
        await #expect(lower.callCount == 0, "lower must not run when now is out of range")
    }

    @Test("now within the 24-hour window is accepted and propagates to the admission clock")
    func nowPropagatesInsideAdmission() async throws {
        let wallNow = Date(timeIntervalSince1970: 1_700_000_000)
        let auth = try await dreamCeilingAuthority(wallNow: wallNow)
        // Use a lower that records the admission.now it receives.
        let lower = NowCaptureLower()
        let service = AriaV2Dream.Service(authority: auth, lower: lower)
        let callerNow = wallNow.addingTimeInterval(2 * 3600) // 2 hours ahead — within ceiling
        let fmt = ISO8601DateFormatter()
        _ = try await service.execute(arguments: .object([
            "now": .string(fmt.string(from: callerNow)),
        ]))
        let captured = await lower.capturedNow
        // ISO8601DateFormatter round-trips with 1-second precision; allow ±1 s.
        let diff = abs((captured ?? .distantPast).timeIntervalSince(callerNow))
        #expect(diff <= 1, "admission.now must match the provided caller now; got diff=\(diff)s")
    }

    private func dreamCeilingAuthority(wallNow: Date) async throws -> CeilingAuthority {
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: "dream-ceiling-test"), identityKeyStore: InMemoryEstateIdentityKeyStore(), now: wallNow)
        return CeilingAuthority(
            admission: .init(
                estateID: handle.estateUUID, handle: handle, callerBinding: "test-caller",
                authorizationGeneration: "test-generation", now: wallNow,
                sessionID: dreamTestSessionID),
            wallNow: wallNow)
    }

    private actor CountingLower: AriaV2Dream.Lower {
        var callCount: Int = 0
        func run(
            _ admission: AriaV2Dream.Admission,
            request: AriaV2Dream.Request
        ) async -> Result<AriaV2Dream.SourceOutcome, AriaV2Dream.Failure> {
            callCount += 1
            return .success(.completed(.init(
                candidatesConsidered: 0, proposalsEmitted: [],
                suppressedDuplicates: 0, belowThreshold: 0,
                contradictionsProposed: 0, contradictionCandidatesBorderline: 0)))
        }
    }

    private actor NowCaptureLower: AriaV2Dream.Lower {
        var capturedNow: Date?
        func run(
            _ admission: AriaV2Dream.Admission,
            request: AriaV2Dream.Request
        ) async -> Result<AriaV2Dream.SourceOutcome, AriaV2Dream.Failure> {
            capturedNow = admission.now
            return .success(.completed(.init(
                candidatesConsidered: 0, proposalsEmitted: [],
                suppressedDuplicates: 0, belowThreshold: 0,
                contradictionsProposed: 0, contradictionCandidatesBorderline: 0)))
        }
    }
}
