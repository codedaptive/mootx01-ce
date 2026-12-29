import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - branchHandle(for:)

    /// Resolve a tracked branch by its `BranchID` to its `BranchHandle`.
    ///
    /// Branches are retained in the kit's registry through every lifecycle
    /// state (active / won / merged / discarded) from `glkDeriveBranch`
    /// until the kit is released (the audit trail must remain reachable,
    /// GLK SPEC I-7). This read accessor lets a *stateless* caller recover a live
    /// handle from a `BranchID` a prior call surfaced — notably the
    /// ARIA_MCP recipe surface, where a recipe's `run` and its
    /// human-confirmed promotion arrive as two separate stateless
    /// `tools/call` invocations against one long-lived kit. Returns nil
    /// when no branch with that id was derived by this kit instance.
    ///
    /// Read-only: it neither mints nor mutates branch state. Promotion,
    /// merge, and discard still flow through `glkPromoteBranch` /
    /// `glkMergeDrawers` / `BranchHandle.discard(now:)` — the write surface is
    /// unchanged.
    func branchHandle(for branchID: BranchID) -> (any BranchHandle)? {
        branches[branchID]
    }
}
