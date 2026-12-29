import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {
    /// Open a deferral of inline fact vectors for `handle`: until the matching
    /// `endDeferredFactVectors`, a filed fact is stored with its vector debt
    /// set (bit 14 clear) instead of being encoded alone. A bulk import files
    /// thousands of facts in a row, and one encoder call per fact runs the
    /// accelerator at batch size one. Deferrals nest. A handle not in the
    /// registry throws `estateNotOpen` before the deferral is opened.
    public func beginDeferredFactVectors(_ handle: EstateHandle) throws {
        _ = try estate(for: handle)
        factVectorDeferrals[handle, default: 0] += 1
    }
}
