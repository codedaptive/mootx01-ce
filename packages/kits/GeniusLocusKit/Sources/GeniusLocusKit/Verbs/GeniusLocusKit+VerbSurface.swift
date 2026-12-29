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

/// The unified nine-verb surface on `GeniusLocusKit`.
///
/// Per the architecture spec §7.8 and the engineering cookbook §10,
/// the substrate's vocabulary is nine verbs: `capture`, `recall`,
/// `mutate`, `withdraw`, `expunge`, `reanchor`, `learn`, `propose`,
/// and `associate`. These extensions express each verb once on the
/// GeniusLocusKit actor. Each verb takes an `EstateHandle` (so the
/// caller addresses one estate per call) plus a typed frame, looks
/// the estate up through `estate(for:)`, dispatches to LocusKit's
/// `Estate` verb surface, and surfaces the result. The GLK actor's
/// isolation serializes verb dispatch per kit instance; each LocusKit
/// `Estate` is itself an actor and serializes its own writes.
///
/// Audit emission happens through LocusKit's per-kit audit path.
///
/// Error mapping: all nine verbs dispatch to live LocusKit estate
/// methods. A verb whose dependency is genuinely unavailable surfaces
/// `LocusKitError.notSupported` (or an `.invalidContent` carrying
/// "not yet implemented"); the GLK boundary re-raises that as
/// `VerbError.notSupportedByEstate(verb:)` so callers see a single
/// case. LocusKit discipline violations become `VerbError.disciplineViolation`
/// with raw belief states unchanged, except the LocusKit S-3 ever-accepted refusal,
/// which remains `VerbError.everAcceptedRefused`. A PersistenceKit `StorageError`
/// becomes `VerbError.underlyingStorageFailure(verb:class:reason:)`, carrying its
/// class. Other failures become `VerbError.underlyingEstateFailure(verb:reason:)`.
public extension GeniusLocusKit {

    // MARK: - Mount-state gate

    /// Require that `handle` is in the `.mounted` state before accepting a verb call.
    ///
    /// Quiesced and draining estates have signalled intent to stop accepting new
    /// work (the ARIA_MCP admin plane calls quiesce/drain before close). Any verb
    /// dispatched after quiesce must be rejected with `estateQuiesced` so callers
    /// receive a clear refusal rather than an unexpected success or a race against
    /// close.
    ///
    /// A handle with no entry in `mountStates` is treated as `.mounted`, so a
    /// map miss does not reject the call. The mount check is
    /// `requireMountedForRead(_:)`; this gate adds the recall-generation bump
    /// for every verb but the reads.
    ///
    /// - Parameters:
    ///   - handle: The estate handle being addressed.
    ///   - verb: The verb name, included in the error for diagnostics.
    /// - Throws: `GeniusLocusKitError.estateQuiesced` if the estate is quiesced or draining.
    internal func requireMounted(_ handle: EstateHandle, verb: String) throws {
        try requireMountedForRead(handle)
        // Every verb through this gate but the reads (recall, the `query*`
        // signal reads, signalCapabilities) writes: a recall's cached fetch
        // must not outlive it.
        if verb != "recall", verb != "signalCapabilities", !verb.hasPrefix("query") {
            bumpRecallGeneration(handle)
        }
    }
}
