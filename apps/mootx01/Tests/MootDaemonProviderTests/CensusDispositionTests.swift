// One suite's tests (181 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// Estate convergence adversarial matrix: census disposition golden vectors (pure judge).
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - 3. Census disposition golden vectors

private let estateB = UUID(uuidString: "BBBBBBBB-0000-4000-8000-00000000000B")!

/// A present, checkpointed candidate main.
private func presentMain(digest: String, bytes: UInt64 = 4096) -> CensusCandidateRecord.Main {
    .present(bytes: bytes, device: 7, inode: 42, linkCount: 1, digestSHA256Hex: digest)
}

private func candidate(
    _ candidateClass: EstateCandidateClass,
    main: CensusCandidateRecord.Main,
    wal: CensusCandidateRecord.WAL = .absent,
    encryption: EncryptionPosture = .encrypted,
    key: KeyReachability = .reachableWithoutMint,
    identity: CensusIdentity? = nil,
    receipt: ReceiptCoverage = .none
) -> CensusCandidateRecord {
    CensusCandidateRecord(
        candidateClass: candidateClass, main: main, wal: wal,
        encryption: encryption, keyReachability: key,
        identity: identity, receiptCoverage: receipt
    )
}

@Suite("Census dispositions (pure judge, golden vectors)")
struct CensusDispositionTests {

    @Test("no candidates and no canonical → none-found")
    func noneFound() {
        let observation = CensusObservation(candidates: [], canonical: nil, siblings: [])
        #expect(DefaultEstateCensus.judge(observation) == .noneFound)
    }

    @Test("absent mains everywhere → none-found")
    func absentMains() {
        let observation = CensusObservation(
            candidates: [candidate(.sandboxedPro, main: .absent), candidate(.swiftCE, main: .absent)],
            canonical: nil, siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation) == .noneFound)
    }

    @Test("exactly one identity-verified candidate → one-valid")
    func exactlyOneValid() {
        let observation = CensusObservation(
            candidates: [candidate(.sandboxedPro, main: presentMain(digest: "d1"), identity: identity(estateA))],
            canonical: nil, siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation) == .exactlyOneValid(.sandboxedPro))
    }

    @Test("one candidate with UNVERIFIABLE identity → hard stop, never one-valid")
    func unverifiableNeverElects() {
        let observation = CensusObservation(
            candidates: [candidate(.rustCE, main: presentMain(digest: "d1"), identity: nil)],
            canonical: nil, siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation)
                == .multipleEstatesHardStop(.unverifiableCandidate))
    }

    @Test("a live WAL beside an otherwise valid candidate → hard stop (unquiesced source)")
    func liveWALNeverElects() {
        let observation = CensusObservation(
            candidates: [candidate(
                .community, main: presentMain(digest: "d1"),
                wal: .present(bytes: 8192), identity: identity(estateA)
            )],
            canonical: nil, siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation)
                == .multipleEstatesHardStop(.unverifiableCandidate))
    }

    @Test("canonical + receipt-covered unchanged source → already-converged")
    func alreadyConverged() {
        let observation = CensusObservation(
            candidates: [candidate(
                .sandboxedPro, main: presentMain(digest: "d1"),
                identity: identity(estateA), receipt: .coveredUnchanged
            )],
            canonical: candidate(.canonical, main: presentMain(digest: "d2"), identity: identity(estateA)),
            siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation) == .alreadyConverged)
    }

    @Test("canonical + receipt-covered source whose digest CHANGED → hard stop (diverged)")
    func divergedFromReceipt() {
        let observation = CensusObservation(
            candidates: [candidate(
                .sandboxedPro, main: presentMain(digest: "d1-changed"),
                identity: identity(estateA), receipt: .coveredChanged
            )],
            canonical: candidate(.canonical, main: presentMain(digest: "d2"), identity: identity(estateA)),
            siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation)
                == .multipleEstatesHardStop(.divergedFromReceipt))
    }

    @Test("byte-identical checkpointed same-UUID duplicates → report, delete none")
    func byteIdenticalDuplicates() {
        let observation = CensusObservation(
            candidates: [
                candidate(.swiftCE, main: presentMain(digest: "same"), identity: identity(estateA)),
                candidate(.rustCE, main: presentMain(digest: "same"), identity: identity(estateA)),
            ],
            canonical: nil, siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation)
                == .byteIdenticalDuplicates(reported: [.swiftCE, .rustCE]))
    }

    @Test("same digest but DIFFERENT estate UUIDs → hard stop, not duplicates")
    func sameBytesDifferentIdentity() {
        let observation = CensusObservation(
            candidates: [
                candidate(.swiftCE, main: presentMain(digest: "same"), identity: identity(estateA)),
                candidate(.rustCE, main: presentMain(digest: "same"), identity: identity(estateB)),
            ],
            canonical: nil, siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation)
                == .multipleEstatesHardStop(.multipleDistinctCandidates))
    }

    @Test("two distinct nonempty candidates → hard stop")
    func multipleDistinct() {
        let observation = CensusObservation(
            candidates: [
                candidate(.sandboxedPro, main: presentMain(digest: "d1"), identity: identity(estateA)),
                candidate(.community, main: presentMain(digest: "d2"), identity: identity(estateB)),
            ],
            canonical: nil, siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation)
                == .multipleEstatesHardStop(.multipleDistinctCandidates))
    }

    @Test("siblings are reported and never elect or block")
    func siblingsExcluded() {
        let observation = CensusObservation(
            candidates: [candidate(.sandboxedPro, main: presentMain(digest: "d1"), identity: identity(estateA))],
            canonical: nil, siblings: ["research", "work"]
        )
        #expect(DefaultEstateCensus.judge(observation) == .exactlyOneValid(.sandboxedPro))
    }

    @Test("canonical alone with no legacy candidates → already-converged")
    func canonicalOnly() {
        let observation = CensusObservation(
            candidates: [],
            canonical: candidate(.canonical, main: presentMain(digest: "d2"), identity: identity(estateA)),
            siblings: []
        )
        #expect(DefaultEstateCensus.judge(observation) == .alreadyConverged)
    }

    @Test("the disposition wire encodings are stable and enumerated")
    func wireEncodings() {
        #expect(CensusDisposition.allWireEncodings == [
            "none-found", "one-valid", "already-converged",
            "byte-identical-duplicates", "multiple-estates-hard-stop",
        ])
    }
}
