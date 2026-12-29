import Foundation
import LocusKit
import SubstrateTypes

/// Handle-scoped estate reads for access surfaces.
///
/// ARIA and the other consumers above GeniusLocusKit address an estate by
/// `EstateHandle` and never hold the `LocusKit.Estate` behind it: GLK resolves
/// the handle, delegates to the one `Estate` method the read needs, and returns
/// the result (the B-1 pattern `recallTunnels` and the dreaming reads follow).
/// Each method here mirrors an `Estate` method by name and argument labels,
/// with the handle as the leading `in:` argument: `kit.getDrawers(in: handle,
/// ids:hydrationLevel:)` wraps `Estate.getDrawers(ids:hydrationLevel:)`.
///
/// Every method throws `GeniusLocusKitError.estateNotOpen` for a stale handle.
public extension GeniusLocusKit {
    /// KG facts filtered by exact subject and/or exact source drawer id at the
    /// SQL layer; both `nil` reads every fact. Unlike `recallKGFacts(_:)` this
    /// applies no sensitivity ceiling, so callers gate the result themselves.
    /// Delegates to `Estate.kgFacts(subjectEq:sourceDrawerIDEq:)`.
    func kgFacts(
        in handle: EstateHandle,
        subjectEq: String? = nil,
        sourceDrawerIDEq: String? = nil
    ) async throws -> [KGFact] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.kgFacts(subjectEq: subjectEq, sourceDrawerIDEq: sourceDrawerIDEq)
    }
}
