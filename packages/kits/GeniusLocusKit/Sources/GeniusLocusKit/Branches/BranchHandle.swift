import Foundation
import LocusKit

/// Read-write handle to a COW branch estate.
///
/// A branch is a logical copy of a parent estate at derivation time.
/// The parent is NEVER modified by any branch operation — GLK SPEC
/// invariant I-7. Rows captured into a branch are isolated until explicitly
/// promoted into the parent via `glkPromoteBranch` or
/// `glkMergeDrawers` on the `GeniusLocusKit` verb surface.
///
/// Conforming types are `AnyObject` (reference semantics) so that
/// multiple callers sharing the same handle observe consistent status
/// transitions without copying.
public protocol BranchHandle: Sendable, AnyObject {

    /// Stable identifier minted at derivation time.
    var branchID: BranchID { get }

    /// Human-readable label supplied by the caller at derivation.
    var name: String { get }

    /// Current lifecycle status. Synchronous — the concrete
    /// implementation backs this with a lock rather than actor
    /// isolation so callers in any concurrency context can read it
    /// without `await`.
    var status: BranchStatus { get }

    /// The reason recorded by `disqualify(reason:)`, or nil when the branch
    /// is not disqualified.
    ///
    /// This marker is orthogonal to `status`: a disqualified branch stays
    /// `.active` and keeps its rows. It is not a `BranchStatus` case.
    var disqualificationReason: String? { get }

    /// `true` while `disqualificationReason` is non-nil. Derived from that
    /// reason rather than stored beside it, so the two cannot disagree.
    var isDisqualified: Bool { get }

    /// Generation depth: 1 for a branch derived directly from an
    /// estate handle, 2 for a branch derived from another branch, etc.
    var lineageDepth: Int { get }

    /// Capture a new drawer into this branch estate only.
    ///
    /// - Parameter now: The caller's capture instant, used for the filed time
    ///   unless `frame.captureDate` is set. An explicit `eventTime` is preserved.
    /// - Returns: the stored `Drawer` with a generated ID.
    /// - Throws: if the underlying estate write fails.
    func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer

    func recall(_ frame: RecallFrame, now: Date) async throws -> [Drawer]

    /// Transition this branch to `.discarded`.
    ///
    /// After discarding, the copied rows are released and `recall` returns
    /// no rows. The parent is not modified. Discard also clears any
    /// disqualification marker, so `disqualificationReason` becomes nil.
    /// Discard is the only way out of a disqualified branch: promotion and
    /// merge refuse it.
    ///
    /// - Parameter now: The caller's instant; the released branch stamps its
    ///   sentinel estates with it.
    func discard(now: Date) async throws

    /// Mark this branch as disqualified, recording `reason` verbatim.
    ///
    /// A disqualified branch stays `.active` and keeps its rows, so it still
    /// counts toward the active-branch quota. Promotion and merge refuse it
    /// until it is discarded. The first reason is kept: a second call throws
    /// rather than overwrite it.
    ///
    /// - Parameter reason: Why the branch is disqualified. Stored as given,
    ///   but a reason that is empty or only whitespace is refused.
    /// - Throws:
    ///   - `GeniusLocusKitError.branchNotActive` if the branch is not `.active`.
    ///   - `GeniusLocusKitError.emptyDisqualificationReason` if `reason` is
    ///     empty or whitespace-only. The branch is left unchanged.
    ///   - `GeniusLocusKitError.branchDisqualified` if the branch is already
    ///     disqualified. The error carries the original reason.
    func disqualify(reason: String) async throws

    func compareToParent(over interval: DateInterval, now: Date) async throws -> DifferentialReport
}
