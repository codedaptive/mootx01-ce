// CommunitySourceEstateAccessTests+Census.swift
//
// CommunitySourceEstateAccess acceptance tests: the census identifies a daemon-owned
// canonical estate and hard-stops on a nil identity or several distinct candidates.
//
// Tests the production SourceEstateAccess conformer against real plaintext
// estates created by TwentyRowEstateFixture. The fixture generates a
// twenty-drawer estate with kg_facts; every test gets a clean temp directory.

import Testing
import Foundation
import PersistenceKitSQLite
import SQLite3
@testable import MootCommunityDaemon
import MootDaemonProvider
import LocusKitEstateFixture

// MARK: - Census correctly identifies daemon-owned canonical estate

@Test("A1a-S5: census correctly identifies a daemon-owned canonical estate")
func censusIdentifiesCanonicalEstate() async throws {
    let manifest = try await TwentyRowEstateFixture.generateInTemporaryDirectory()
    defer { TwentyRowEstateFixture.cleanup(manifest) }

    // Read the true identity via CommunitySourceEstateAccess.
    let access = CommunitySourceEstateAccess(estateURL: manifest.estateURL, keyBytes: nil)
    try await access.openExclusive()
    let identity = try await access.readIdentity()
    try await access.close()

    // Build a canonical candidate record carrying that identity.
    // A "canonical" estate is one where:
    //   - main file is present (isNonEmpty = true)
    //   - WAL is absent (checkpointed)
    //   - identity is verified (non-nil)
    let canonicalCandidate = CensusCandidateRecord(
        candidateClass: .canonical,
        main: .present(
            bytes: 4096,
            device: 1,
            inode: 1,
            linkCount: 1,
            digestSHA256Hex: "aaaa"
        ),
        wal: .absent,
        encryption: .plaintext,
        keyReachability: .reachableWithoutMint,
        identity: identity,
        receiptCoverage: .none
    )

    // An observation with ONLY the canonical present and NO legacy candidates
    // must judge as alreadyConverged (migration is done or never needed).
    let observation = CensusObservation(
        candidates: [],
        canonical: canonicalCandidate,
        siblings: []
    )
    let disposition = DefaultEstateCensus.judge(observation)

    #expect(
        disposition == .alreadyConverged,
        "A canonical-only observation with a verified identity must judge as alreadyConverged"
    )
}

// MARK: - Census hard-stops on ambiguous input (nil identity)

@Test("A1a-S6: census hard-stops on a candidate with nil identity (KONG-2 conservatism)")
func censusHardStopsOnNilIdentity() {
    // A candidate whose identity could not be verified: identity: nil.
    // An unverifiable candidate MUST produce a hard stop, never an election.
    let unverifiableCandidate = CensusCandidateRecord(
        candidateClass: .swiftCE,
        main: .present(
            bytes: 4096,
            device: 1,
            inode: 1,
            linkCount: 1,
            digestSHA256Hex: "bbbb"
        ),
        wal: .absent,
        encryption: .plaintext,
        keyReachability: .reachableWithoutMint,
        identity: nil,    // identity unverifiable → hard stop
        receiptCoverage: .none
    )

    let observation = CensusObservation(
        candidates: [unverifiableCandidate],
        canonical: nil,
        siblings: []
    )
    let disposition = DefaultEstateCensus.judge(observation)

    // Any unverifiable candidate must cause a hard stop.
    if case .multipleEstatesHardStop = disposition {
        // Correct.
    } else {
        Issue.record("Expected multipleEstatesHardStop for a nil-identity candidate, got \(disposition)")
    }
}

@Test("A1a-S6b: census hard-stops on two candidates with distinct UUIDs")
func censusHardStopsOnMultipleDistinctCandidates() async throws {
    // Two estates with different UUIDs — human authority required.
    func makeCandidate(cls: EstateCandidateClass, uuid: UUID, digest: String, inode: UInt64) -> CensusCandidateRecord {
        let identity = CensusIdentity(
            estateIdentifier: uuid,
            schemaVersion: (1 << 16) | 1,
            anchorCounts: ["drawers": 5, "kg_facts": 2]
        )
        return CensusCandidateRecord(
            candidateClass: cls,
            main: .present(bytes: 4096, device: 1, inode: inode, linkCount: 1, digestSHA256Hex: digest),
            wal: .absent,
            encryption: .plaintext,
            keyReachability: .reachableWithoutMint,
            identity: identity,
            receiptCoverage: .none
        )
    }

    let candidate1 = makeCandidate(
        cls: .community,
        uuid: UUID(uuidString: "AAAAAAAA-0000-4000-8000-000000000001")!,
        digest: "aabb",
        inode: 1
    )
    let candidate2 = makeCandidate(
        cls: .swiftCE,
        uuid: UUID(uuidString: "BBBBBBBB-0000-4000-8000-000000000002")!,
        digest: "ccdd",
        inode: 2
    )

    let observation = CensusObservation(candidates: [candidate1, candidate2], canonical: nil, siblings: [])
    let disposition = DefaultEstateCensus.judge(observation)

    if case .multipleEstatesHardStop = disposition {
        // Correct: multiple distinct identities require human authority.
    } else {
        Issue.record(
            "Expected multipleEstatesHardStop for two distinct UUIDs, got \(disposition)"
        )
    }
}
