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
    /// Assert a branch is being promoted/merged into the estate it was
    /// derived from (E-2).
    ///
    /// Promotion re-captures branch content into `handle`'s estate. The
    /// destination must equal `branch.parentEstate`; otherwise content would
    /// silently cross an estate boundary — and, under per-estate keys, a key
    /// boundary. `parentEstate` is a `LocusKit.Estate` actor, so reading its
    /// `estateUUID` requires `await`.
    internal func assertPromotionTarget(_ branch: EstateBranch, into handle: EstateHandle) async throws {
        let parentUUID = await branch.parentEstate.estateUUID
        guard handle.estateUUID == parentUUID else {
            throw GeniusLocusKitError.invalidPromotionTarget(
                branchID: branch.branchID,
                expectedEstateUUID: parentUUID,
                actualEstateUUID: handle.estateUUID
            )
        }
    }
}
