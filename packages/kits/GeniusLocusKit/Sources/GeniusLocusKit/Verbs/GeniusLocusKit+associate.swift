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
    // MARK: - associate

    /// Create an association between two rows in the estate addressed by `handle`.
    ///
    /// Constructs a `LocusKit.AssociateFrame` from the GLK-level frame and
    /// delegates to `Estate.associate` with `now`. LocusKit failures become
    /// `VerbError` via `remap`, including typed discipline refusals. Per
    /// cookbook §10.8.
    ///
    /// - Parameters:
    ///   - handle: the estate to associate in. Must be mounted in this kit.
    ///   - frame: the two rows to associate and the association's weight.
    ///   - now: the caller's instant, passed to `Estate.associate`; it stamps
    ///     the association's `filedAt` (GENIUSLOCUSKIT_SPEC I-8).
    @discardableResult
    func associate(
        _ handle: EstateHandle, _ frame: AssociateFrame, now: Date
    ) async throws -> LocusKit.Association {
        try requireMounted(handle, verb: "associate")
        let estate = try estate(for: handle)
        let locusFrame = LocusKit.AssociateFrame(
            a: frame.a,
            b: frame.b,
            weight: frame.weight
        )
        do {
            return try await estate.associate(locusFrame, now: now)
        } catch {
            throw remap(verb: "associate", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
