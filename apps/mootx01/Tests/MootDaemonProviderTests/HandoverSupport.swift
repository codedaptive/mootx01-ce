import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Lease custody and the eight-step handover: shared fixtures
//
// The installation root, signing identities, estate proof and generations shared
// by HandoverLeaseTests and HandoverCoordinatorTests, plus the lease helpers
// (kept here so HandoverLeaseTests.swift stays under 300 lines).

let leaseRoot = [UInt8](repeating: 5, count: 32)

func makeLeaseAuthority(
    scratch: ScratchDirectory, clock: FixedClock = FixedClock(), random: SeededRandom = SeededRandom()
) -> LeaseAuthority {
    LeaseAuthority(
        journal: LeaseConsumptionJournal(fileURL: scratch.url.appendingPathComponent("lease.journal")),
        clock: clock.closure,
        randomBytes: random.closure
    )
}

let sourceIdentity = SigningIdentityDescriptor(
    teamIdentifier: testTeam, bundleIdentifier: "com.codedaptive.mootx01.source", signingClass: .developerID
)
let targetIdentity = SigningIdentityDescriptor(
    teamIdentifier: testTeam, bundleIdentifier: "com.codedaptive.mootx01.target", signingClass: .appleDistribution
)
let leaseEstate = EstateReadyProof(
    estateIdentifier: UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!, schemaVersion: 12
)
let leaseGenerations = ProviderGenerations(credential: 1, provider: 2, descriptor: 3)
let targetInstance = UUID(uuidString: "BBBBBBBB-0000-0000-0000-000000000002")!

func issuedLease(
    authority: LeaseAuthority, sourceInstance: UUID = UUID()
) -> HandoverLease {
    authority.issue(
        estate: leaseEstate,
        sourceInstance: sourceInstance, targetInstance: targetInstance,
        sourceIdentity: sourceIdentity, targetIdentity: targetIdentity,
        generations: leaseGenerations,
        installationRoot: leaseRoot
    )
}
