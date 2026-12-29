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
    // MARK: - learn

    /// Ingest a learned reference into the estate addressed by `handle`.
    ///
    /// `learn` is grounding-driven per AriaLexiconLib's flow taxonomy: it
    /// pulls authoritative external reference content into the substrate.
    /// Delegates to `Estate.learn`, which derives the reference's genuine
    /// lattice anchor from `frame.source` (a `SourceCatalogEntry`) — never a
    /// sentinel — and persists a `LearnedReference`. Per cookbook §10.9 /
    /// spec § 7.8.2.
    ///
    /// - Parameter now: the caller's instant (SPEC I-8), passed to
    ///   `Estate.learn` as the instant the reference is learned at.
    /// - Returns: the persisted `LearnedReference`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale;
    ///   `VerbError` mapped from `LocusKitError.invalidContent` when
    ///   `frame.handle` is empty (the only fail-loud path on a valid call).
    @discardableResult
    func learn(_ handle: EstateHandle, _ frame: LearnFrame, now: Date) async throws -> LocusKit.LearnedReference {
        try requireMounted(handle, verb: "learn")
        let estate = try estate(for: handle)
        do {
            return try await estate.learn(frame, now: now)
        } catch {
            throw remap(verb: "learn", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
