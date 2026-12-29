import Foundation
import IntellectusLib
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - glkDeriveBranch (from estate handle)

    /// Maximum number of simultaneously ACTIVE branches this kit will hold.
    /// Each active branch retains a full in-memory copy of its parent's rows,
    /// so an unbounded active set is a memory-exhaustion vector for any caller
    /// that can trigger derivation. Terminal branches (won/merged/discarded)
    /// release their rows and do not count. A disqualified branch is still
    /// active and still holds its rows, so it counts until it is discarded.
    static let maxActiveBranches = 64

    /// Refuse a new derivation when the active-branch quota is reached.
    /// Terminal branches have released their rows and do not count.
    private func checkActiveBranchQuota() throws {
        let active = branches.values.filter { $0.status == .active }.count
        guard active < Self.maxActiveBranches else {
            throw GeniusLocusKitError.activeBranchQuotaExceeded(
                active: active, maximum: Self.maxActiveBranches)
        }
    }

    /// Derive a COW branch from the estate addressed by `handle`.
    ///
    /// All rows currently in the parent estate are copied into a fresh
    /// in-memory branch estate at derivation time. The parent is never
    /// modified by branch operations — GLK SPEC invariant I-7.
    ///
    /// - Parameters:
    ///   - name: Human-readable label for the new branch.
    ///   - handle: The estate to derive from. Must be open in this kit.
    ///   - now: The snapshot filing instant; each copy keeps its source `eventTime`.
    /// - Returns: An active `BranchHandle` with `lineageDepth == 1`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func glkDeriveBranch(name: String, from handle: EstateHandle, now: Date) async throws -> any BranchHandle {
        try checkActiveBranchQuota()
        let parentEstate = try estate(for: handle)
        let snapshotRows = try await recallRows(from: parentEstate, now: now)
        let branch = try await EstateBranch(
            name: name,
            parentEstate: parentEstate,
            snapshotRows: snapshotRows,
            lineageDepth: 1,
            now: now
        )
        branches[branch.branchID] = branch
        GLKLog.kit.debug("glkDeriveBranch '\(name, privacy: .public)' from estate \(handle.estateUUID, privacy: .public)")
        return branch
    }

    /// Derive a COW branch from an existing branch (branch-of-branch).
    ///
    /// All rows currently in `parentBranch` are copied into a fresh
    /// in-memory branch estate. The new branch's `lineageDepth` is
    /// `parentBranch.lineageDepth + 1`.
    ///
    /// - Parameters:
    ///   - name: Human-readable label for the new branch.
    ///   - parentBranch: The branch to derive from.
    ///   - now: The snapshot filing instant; each copy keeps its source `eventTime`.
    /// - Returns: An active `BranchHandle` with depth incremented by 1.
    func glkDeriveBranch(name: String, fromBranch parentBranch: any BranchHandle, now: Date) async throws -> any BranchHandle {
        // Cast to the concrete type to access `branchEstate` for row recall.
        // Registry membership check ensures the parent branch was derived by
        // THIS kit instance; branches from a different GeniusLocusKit actor
        // may pass the type cast but are not tracked here.
        try checkActiveBranchQuota()
        guard let concreteBranch = parentBranch as? EstateBranch else {
            throw GeniusLocusKitError.branchNotTracked(branchID: parentBranch.branchID)
        }
        guard branches[concreteBranch.branchID] != nil else {
            throw GeniusLocusKitError.branchNotTracked(branchID: concreteBranch.branchID)
        }
        let snapshotRows = try await recallRows(from: concreteBranch.branchEstate, now: now)
        let branch = try await EstateBranch(
            name: name,
            parentEstate: concreteBranch.branchEstate,
            snapshotRows: snapshotRows,
            lineageDepth: concreteBranch.lineageDepth + 1,
            now: now
        )
        branches[branch.branchID] = branch
        GLKLog.kit.debug("glkDeriveBranch '\(name, privacy: .public)' from branch '\(parentBranch.name, privacy: .public)'")
        return branch
    }

    /// Drain all unconfirmed rows from a LocusKit estate into an array.
    /// Used by `glkDeriveBranch` to snapshot the parent or parent-branch
    /// estate at derivation time; `now` is the derive verb's instant, the
    /// one the branch files its snapshot at.
    ///
    /// `.full` hydration is required because the snapshot rows are immediately
    /// re-captured into the branch estate via `Estate.capture`, which requires
    /// non-empty content. Per spec § 7.3, `.structured` returns `content = ""`
    /// (no blob reads), so a `.structured` snapshot would fail the capture
    /// guard. This is an internal, bounded read: the rows are not returned to
    /// callers, so loading blobs here is O(estate) and intentional.
    private func recallRows(from estate: LocusKit.Estate, now: Date) async throws -> [Drawer] {
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        let stream = await estate.recall(frame, now: now)
        var rows: [Drawer] = []
        for await page in stream {
            rows.append(contentsOf: page.rows)
        }
        return rows
    }
}
