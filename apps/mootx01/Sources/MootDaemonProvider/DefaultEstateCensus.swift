import Foundation
import AriaMCP

// MARK: - The default-estate census
//
// The census is PURE OBSERVATION plus one pure disposition function, the
// exact shape of `ArbiterObservation` + `ProviderArbiter.arbitrate`: the
// caller assembles a snapshot of every legacy default-estate candidate, and
// `DefaultEstateCensus.judge` maps that snapshot deterministically onto one
// of five dispositions. Pure on purpose — a census that reads the world while
// judging it can be raced; this one judges an assembled snapshot, so two
// judges given the same observation MUST agree, which the golden-vector tests
// pin.
//
// Conservatism is the contract: a candidate whose estate identity
// cannot be verified classifies TOWARD the hard stop, never toward "one
// valid". Unverifiable includes a live (non-empty) WAL — an unquiesced source
// has no stable identity to verify. MULTIPLE_ESTATES_HARD_STOP is never
// auto-resolved: no newest-wins, no merge, no overwrite, no delete, no silent
// default. Human authority selects, in a later governed action.
//
// The observation ASSEMBLY has two production tiers:
//   - the file-level tier (presence, bytes, device/inode/link posture, SHA-256
//     digest, encryption posture from the SQLite magic header, key
//     reachability via a read-only probe, receipt lineage) is implementable
//     with this module's own primitives and ships in the shell's census mode;
//   - the identity tier (read-only estate UUID / schema / anchor counts)
//     crosses the injected `SourceEstateAccess` seam, which has no production
//     conformer in this module (frozen package graph; none exists yet).
//     A production census therefore reports
//     those candidates as identity-unverifiable, and the judge hard-stops
//     conservatively rather than electing anything.

/// The pure census judge.
public enum DefaultEstateCensus {

    /// Judge one census observation.
    ///
    /// Precedence, in order:
    /// 1. Nothing nonempty anywhere → `noneFound`.
    /// 2. Canonical present → every nonempty legacy candidate must be the
    ///    unchanged receipt-covered source (`alreadyConverged`); a changed
    ///    covered source is `divergedFromReceipt`; anything else nonempty
    ///    beside a canonical is the hard stop (a second uncovered estate).
    /// 3. No canonical: any unverifiable nonempty candidate (nil identity or
    ///    live WAL) → hard stop, never an election.
    /// 4. Exactly one verified candidate → `exactlyOneValid`.
    /// 5. Several verified candidates: same UUID AND same digest AND all
    ///    checkpointed → `byteIdenticalDuplicates` (report, delete none);
    ///    anything else → `multipleDistinctCandidates`.
    ///
    /// Siblings never participate (reported upstream, excluded here).
    public static func judge(_ observation: CensusObservation) -> CensusDisposition {
        let nonEmpty = observation.candidates.filter { $0.isNonEmpty }
        let canonicalPresent = observation.canonical?.isNonEmpty == true

        // 1. Nothing anywhere.
        if nonEmpty.isEmpty && !canonicalPresent {
            return .noneFound
        }

        // 2. A canonical estate exists: legacy candidates may only be the
        //    retained, unchanged sources a committed receipt covers.
        if canonicalPresent {
            if nonEmpty.isEmpty { return .alreadyConverged }
            if nonEmpty.contains(where: { $0.receiptCoverage == .coveredChanged }) {
                return .multipleEstatesHardStop(.divergedFromReceipt)
            }
            if nonEmpty.allSatisfy({ $0.receiptCoverage == .coveredUnchanged }) {
                return .alreadyConverged
            }
            // A nonempty legacy estate beside a canonical with NO receipt
            // lineage is a second estate nobody accounted for.
            return .multipleEstatesHardStop(.multipleDistinctCandidates)
        }

        // 3. No canonical. Unverifiable never elects: identity must be
        //    verified AND the source quiesced (empty WAL) to count as valid.
        let unverifiable = nonEmpty.filter { candidate in
            if candidate.identity == nil { return true }
            if case .present = candidate.wal { return true }
            return false
        }
        if !unverifiable.isEmpty {
            return .multipleEstatesHardStop(.unverifiableCandidate)
        }

        // 4. Exactly one verified candidate.
        if nonEmpty.count == 1 {
            return .exactlyOneValid(nonEmpty[0].candidateClass)
        }

        // 5. Several verified candidates: byte-identical same-UUID duplicates
        //    are reported; anything else is the hard stop.
        let identities = Set(nonEmpty.compactMap { $0.identity?.estateIdentifier })
        let digests = Set(nonEmpty.compactMap { candidate -> String? in
            if case .present(_, _, _, _, let digest) = candidate.main { return digest }
            return nil
        })
        if identities.count == 1 && digests.count == 1 {
            return .byteIdenticalDuplicates(reported: nonEmpty.map { $0.candidateClass })
        }
        return .multipleEstatesHardStop(.multipleDistinctCandidates)
    }
}
