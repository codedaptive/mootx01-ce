import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

extension MigrationBenchmark {
    /// Discard disqualified branches as a confirmed step (I-4).
    ///
    /// `run` never discards. This is the explicit step that releases the
    /// disqualified branches `run` marked. It is all-or-nothing: every id is
    /// validated before any discard runs, so one refused id discards none of
    /// them.
    ///
    /// Duplicate ids collapse to one outcome, and an empty list returns no
    /// outcomes. The outcomes are sorted by branch id string.
    ///
    /// Validation walks the distinct ids in that same sorted order, so the
    /// error names the first refused id in that order, whatever its reason.
    /// Error action texts render each id in lowercase hyphenated form.
    ///
    /// - Parameters:
    ///   - branchIDs: the branches to discard. Each must be disqualified or
    ///     already discarded.
    ///   - kit: the kit whose registry resolves the ids.
    ///   - now: the caller's instant, passed unchanged to each branch's
    ///     `discard(now:)`.
    /// - Returns: one outcome per distinct id. `.discarded` for a branch this
    ///   call discarded; `.alreadyDiscarded` for one discarded earlier.
    /// - Throws: `RecipeError.userConfirmationRequired` if an id is not tracked
    ///   by `kit`, names an active branch that is not disqualified (the winner
    ///   or a survivor), or names a branch in a terminal status (`won` or
    ///   `merged`).
    public func confirmDiscard(
        branchIDs: [BranchID],
        kit: GeniusLocusKit,
        now: Date
    ) async throws -> [MigrationDiscardOutcome] {
        try await confirmDiscard(branchIDs: branchIDs, reads: kit, now: now)
    }

    /// The confirmed discard with its branch lookups taken from `reads`; the
    /// public entry passes the GeniusLocusKit actor. `now` is required, as on
    /// the public entry: every caller names the instant. Result and errors as the public entry.
    func confirmDiscard(
        branchIDs: [BranchID],
        reads: some RecipeEstateReads,
        now: Date
    ) async throws -> [MigrationDiscardOutcome] {
        let distinct = Array(Set(branchIDs)).sorted { $0.uuidString < $1.uuidString }

        // Pass 1: classify every id. Any refusal throws here, before a single
        // discard runs. A nil branch marks an id that is already discarded.
        var steps: [(id: BranchID, branch: (any BranchHandle)?)] = []
        for id in distinct {
            guard let branch = await reads.branchHandle(for: id) else {
                throw RecipeError.userConfirmationRequired(
                    action: "discard unknown branch \(branchIDText(id))")
            }
            switch branch.status {
            case .discarded:
                steps.append((id: id, branch: nil))
            case .won, .merged:
                throw RecipeError.userConfirmationRequired(
                    action: "discard branch \(branchIDText(id)) in terminal status \(branch.status.rawValue)")
            case .active:
                guard branch.isDisqualified else {
                    throw RecipeError.userConfirmationRequired(
                        action: "discard branch \(branchIDText(id)) that is not disqualified")
                }
                steps.append((id: id, branch: branch))
            }
        }

        // Pass 2: discard the queued branches. A discard that throws, or that
        // leaves the branch short of `.discarded`, reports `.failed`. The
        // discard clears the branch's disqualification marker.
        var outcomes: [MigrationDiscardOutcome] = []
        outcomes.reserveCapacity(steps.count)
        for step in steps {
            guard let branch = step.branch else {
                outcomes.append(MigrationDiscardOutcome(
                    branchID: step.id, status: .alreadyDiscarded))
                continue
            }
            var status: MigrationDiscardStatus = .failed
            do {
                try await branch.discard(now: now)
                if branch.status == .discarded { status = .discarded }
            } catch {
                status = .failed
            }
            outcomes.append(MigrationDiscardOutcome(branchID: step.id, status: status))
        }
        return outcomes
    }
}
