import Foundation
import LocusKit

/// Fail-closed admission for reads under a live sensitivity grant. A
/// restricted or secret drawer is served only after its read-under-grant
/// audit row is written; a drawer whose write throws is left out with no
/// error and no marker, so the reply looks as if the grant had not lifted it.
/// A rerun that throws adds one rerun-failed line. Pure: the caller supplies
/// the audit write and the rerun, and writes the returned lines to stderr.
enum ReadUnderGrantAudit {
    /// The most reruns `admitWithRerun` makes. Each rerun excludes every
    /// failed id, so a store that keeps refusing would otherwise rerun once
    /// per newly surfaced restricted drawer.
    static let maximumReruns = 3

    /// Audits each restricted or secret candidate once per id, in input order,
    /// and drops every one whose audit throws.
    static func admit(
        _ candidates: [ReadUnderGrantCandidate],
        estateID: UUID,
        grantID: UUID?,
        audit: (ReadUnderGrantCandidate) async throws -> Void
    ) async -> ReadUnderGrantAdmission {
        var state = AuditState(estateID: estateID, grantID: grantID)
        await state.audit(candidates, with: audit)
        return state.admission(of: candidates)
    }

    /// As `admit`, then refills the reply: while a round has a new failure and
    /// fewer than `maximumReruns` reruns have run, `rerun` is called with every
    /// failed id so far, and the restricted candidates in its result that were
    /// not yet audited are audited. No id is audited twice. The last result is
    /// returned with every restricted or secret candidate that did not pass
    /// removed. A rerun that throws ends the reruns, adds one rerun-failed
    /// line after the audit lines, and the last audited result is returned
    /// gated; the rerun's error is not passed on, since it would reveal that a
    /// protected drawer matched.
    static func admitWithRerun(
        initial: [ReadUnderGrantCandidate],
        estateID: UUID,
        grantID: UUID?,
        audit: (ReadUnderGrantCandidate) async throws -> Void,
        rerun: (Set<String>) async throws -> [ReadUnderGrantCandidate]
    ) async -> ReadUnderGrantAdmission {
        var state = AuditState(estateID: estateID, grantID: grantID)
        var current = initial
        var newFailure = await state.audit(current, with: audit)
        var reruns = 0
        while newFailure, reruns < maximumReruns {
            do {
                current = try await rerun(Set(state.failedIDs))
            } catch {
                state.lines.append(ReadUnderGrantAudit.rerunFailedLine(estateID: estateID, grantID: grantID))
                break
            }
            reruns += 1
            newFailure = await state.audit(current, with: audit)
        }
        return state.admission(of: current)
    }

    /// The stderr line for one failed audit write. Every id is lowercased;
    /// `none` stands in for an absent grant id.
    static func diagnosticLine(estateID: UUID, drawerID: String, grantID: UUID?) -> String {
        "[aria-mcp] sensitivity read-under-grant audit failed: "
            + "estate=\(estateID.uuidString.lowercased()) drawer=\(drawerID.lowercased()) grant=\(grantText(grantID))"
    }

    /// The stderr line for a rerun that threw: no drawer and no error text,
    /// with the same lowercasing and `none` rule as `diagnosticLine`.
    private static func rerunFailedLine(estateID: UUID, grantID: UUID?) -> String {
        "[aria-mcp] sensitivity read-under-grant rerun failed: "
            + "estate=\(estateID.uuidString.lowercased()) grant=\(grantText(grantID))"
    }

    private static func grantText(_ grantID: UUID?) -> String {
        grantID.map { $0.uuidString.lowercased() } ?? "none"
    }

    /// The filter a grounded-synthesis frame adds under a live grant, so the
    /// synthesis reads only elevated-or-below drawers and the restricted or
    /// secret drawers whose audit passed.
    static func synthesisFilter(passedRestrictedIDs: Set<String>) -> Filter {
        .any([.sensitivityAtMost(.elevated), .idIn(passedRestrictedIDs)])
    }
}

/// The audit outcomes so far, across every round of one read.
private struct AuditState {
    let estateID: UUID
    let grantID: UUID?
    var passedIDs: Set<String> = []
    var failedIDs: [String] = []
    var lines: [String] = []

    /// Audits each restricted or secret candidate not yet audited; returns
    /// `true` when this round added a failure.
    @discardableResult
    mutating func audit(
        _ candidates: [ReadUnderGrantCandidate],
        with audit: (ReadUnderGrantCandidate) async throws -> Void
    ) async -> Bool {
        let failuresBefore = failedIDs.count
        for candidate in candidates where candidate.needsAudit
            && !passedIDs.contains(candidate.id) && !failedIDs.contains(candidate.id) {
            do {
                try await audit(candidate)
                passedIDs.insert(candidate.id)
            } catch {
                failedIDs.append(candidate.id)
                lines.append(ReadUnderGrantAudit.diagnosticLine(
                    estateID: estateID, drawerID: candidate.id, grantID: grantID))
            }
        }
        return failedIDs.count > failuresBefore
    }

    func admission(of candidates: [ReadUnderGrantCandidate]) -> ReadUnderGrantAdmission {
        ReadUnderGrantAdmission(
            admitted: candidates.filter { !$0.needsAudit || passedIDs.contains($0.id) },
            failedIDs: failedIDs,
            lines: lines)
    }
}
