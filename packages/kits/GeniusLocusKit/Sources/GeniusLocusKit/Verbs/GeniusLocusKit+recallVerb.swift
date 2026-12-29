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
    // MARK: - recall

    /// Recall rows from the estate addressed by `handle`.
    ///
    /// For callers that need no explicit mode or scoring control. Routes through
    /// the Recall Director with `mode: .locusOnly, scoring: .raw, origin: .internal`
    /// and returns the hydrated drawers from the result as a flat array.
    ///
    /// Callers that need multi-lane or scored recall, or that originate from the
    /// ARIA boundary and should enqueue dreaming items, use
    /// `recall(_ handle:, _ request: GLKRecallRequest, now:)` directly with
    /// `origin: .external` set on the request (B-10a enforcement).
    ///
    /// B-10a: this path always passes `origin: .internal`, so dreaming items
    /// are NEVER enqueued for calls through this path. Only the ARIA_MCP boundary
    /// passes `origin: .external`; the dreaming enqueue lives in the scored
    /// `recall(_:_:now:)` method and fires only on external-origin requests.
    ///
    /// - Parameter now: the caller's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   director's recall runs at it.
    /// - Returns: drawers matching the frame's filter chain, in the
    ///   ordering the frame requested.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recall(_ handle: EstateHandle, _ frame: RecallFrame, now: Date) async throws -> [Drawer] {
        try requireMounted(handle, verb: "recall")
        let result = try await recall(handle, GLKRecallRequest(
            frame: frame,
            mode: .locusOnly,
            scoring: .raw,
            limit: frame.limit ?? 50,
            fallback: .failClosed,
            origin: .internal,
            // Sub-span scoring is a matrixAware stage; this raw locus read
            // names the switch off like every other caller.
            subSpanScoring: .off
        ), now: now)
        return result.drawers
    }
}
