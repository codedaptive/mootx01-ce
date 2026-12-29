import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Durable monotonic generations and rotation ordering

@Suite("Rotation (Perkins P7)")
struct RotationTests {

    @Test("rotation bumps the credential generation durably and republished descriptor carries it")
    func rotationBumpsAndRepublishes() async throws {
        let harness = ProviderHarness()
        let activation = try await harness.provider.activate()
        #expect(activation.generations.credential == 1)

        let rotated = try await harness.provider.rotateCredential()
        #expect(rotated.credentialGeneration == 2)
        #expect(rotated.descriptorGeneration > activation.descriptor.descriptorGeneration)

        // The durable record moved too — a fresh store over the same file
        // agrees, so the bump survives restart.
        let file = harness.scratch.url
            .appendingPathComponent("Library/Application Support/MOOTx01/provider/generations.v1")
        let store = GenerationStore(fileURL: file)
        let stored = try store.load()
        #expect(stored?.credential == 2)
    }

    @Test("rotation revokes every session and lease BEFORE republishing")
    func rotationRevokesBeforeRepublish() async throws {
        let harness = ProviderHarness()
        _ = try await harness.provider.activate()
        _ = try await harness.provider.rotateCredential()

        let events = harness.recorder.events
        guard let revokeIndex = events.lastIndex(where: { $0.hasPrefix("sessions.revokeAll") }) else {
            Issue.record("rotation never revoked sessions; events: \(events)")
            return
        }
        // Republication re-proves readiness, so the fresh bind readback is the
        // observable "republish is happening" marker; it must come after the
        // revocation.
        guard let rebindIndex = events.lastIndex(where: { $0.hasPrefix("bind.") }) else {
            Issue.record("rotation never re-proved the bind; events: \(events)")
            return
        }
        #expect(revokeIndex < rebindIndex)
    }

    @Test("outstanding leases are stale after rotation by generation binding")
    func rotationStalesLeases() async throws {
        let scratch = ScratchDirectory()
        let clock = FixedClock()
        let random = SeededRandom()
        let journal = LeaseConsumptionJournal(fileURL: scratch.url.appendingPathComponent("journal"))
        let authority = LeaseAuthority(journal: journal, clock: clock.closure, randomBytes: random.closure)
        let root = [UInt8](repeating: 5, count: 32)
        let estate = EstateReadyProof(estateIdentifier: UUID(), schemaVersion: 3)
        let target = SigningIdentityDescriptor(teamIdentifier: testTeam, bundleIdentifier: "b", signingClass: .appleDistribution)
        let generationsAtIssue = ProviderGenerations(credential: 1, provider: 2, descriptor: 2)
        let lease = authority.issue(
            estate: estate,
            sourceInstance: UUID(), targetInstance: UUID(uuidString: "BBBBBBBB-0000-0000-0000-000000000002")!,
            sourceIdentity: SigningIdentityDescriptor(teamIdentifier: testTeam, bundleIdentifier: "a", signingClass: .developerID),
            targetIdentity: target,
            generations: generationsAtIssue,
            installationRoot: root
        )
        // Rotation happened: current credential generation is now 2.
        let current = ProviderGenerations(credential: 2, provider: 2, descriptor: 3)
        #expect(throws: DaemonProviderError.leaseInvalid(.staleGeneration)) {
            _ = try authority.consume(
                lease, installationRoot: root, asTarget: target,
                targetInstance: lease.targetInstance, currentGenerations: current
            )
        }
    }
}
