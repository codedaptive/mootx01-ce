import Foundation
import LocusKit
import PersistenceKit

/// Errors raised by the GeniusLocusKit unified verb surface.
///
/// Sits alongside `GeniusLocusKitError` (lifecycle and routing) so the
/// verb-layer failure modes are distinguishable from coordinator
/// failures. The two enums never overlap: a coordinator failure that
/// occurs while routing a verb (e.g. handle not in registry) raises
/// `GeniusLocusKitError.estateNotOpen` and is rethrown by the verb
/// boundary unchanged, so callers always see the most specific case.
public enum VerbError: Error, Sendable, CustomStringConvertible {

    /// The verb dispatched through the GLK boundary, reached the
    /// LocusKit estate, and the underlying call failed without a dedicated
    /// `VerbError` mapping. The reason is the underlying error's textual
    /// description; discipline violations use the typed refusal cases and
    /// `remap` carries a `StorageError` as `underlyingStorageFailure`.
    case underlyingEstateFailure(verb: String, reason: String)

    /// The verb failed on a PersistenceKit storage failure, carried with its
    /// class. `class` is the `StorageError`'s `errorClass`; `reason` is that
    /// error's description, for display. Callers classify on the class, never
    /// on the reason.
    case underlyingStorageFailure(verb: String, class: StorageErrorClass, reason: String)

    /// The verb is part of the nine-verb vocabulary but the underlying
    /// estate does not implement it. All nine verbs — and every `mutate`
    /// kind (`.confirm`, `.reject`, `.contest`, `.resolve`, `.accept`,
    /// `.supersede`, `.revive`, `.correctSensitivity`,
    /// `.correctExportability`, `.correctTrust`) — reach a live Estate,
    /// so no current path raises this. It is the generic dispatch error
    /// reserved for an estate type that omits
    /// a verb: the GLK boundary remaps a LocusKit "not yet implemented"
    /// stub error to this case so callers branch on a single case rather
    /// than pattern-matching on LocusKit's internal error strings.
    case notSupportedByEstate(verb: String)

    /// The combination of verb and noun is rejected by the AriaLexiconLib
    /// acceptance matrix (architecture spec §7.2). Carried so callers
    /// see the same shape whether the rejection comes from the lexicon
    /// (illegal combination) or from the substrate (legal but
    /// unimplemented). Only the explicit lexicon conformance checks
    /// raise this case.
    case rejectedByLexicon(verb: String, noun: String)

    /// A `reanchor` frame supplied none of `toRoom`, `toWing`, or
    /// `toLattice`. Raised at the GLK boundary before dispatch so an
    /// empty reanchor (no destination specified at all) does not reach
    /// the substrate as a no-op write. The verb surface accepts a frame
    /// when any one of the three optional fields is non-nil.
    case emptyReanchor(rowID: RowID)

    /// An `expunge` frame's `confirmation` flag was false. Raised at
    /// the GLK boundary because expunge is destructive and the
    /// confirmation is a deliberate two-step protocol.
    case expungeNotConfirmed(rowID: RowID)

    /// GLK's post-storage cross-kit vector-delete step failed after the
    /// LocusKit storage expunge succeeded. Raised by `expunge` when
    /// `Corpus.remove` or `VectorStore.deleteAllVectors` throws.
    ///
    /// Privacy contract (fail-closed): the LocusKit row is already tombstoned
    /// and its verbatim content is gone, but the vector embedding survived.
    /// The caller MUST treat this as an incomplete expunge and must NOT
    /// report the row as fully deleted. Retrying the expunge or surfacing
    /// an error to the user are the only correct responses; silently
    /// swallowing this error leaves a semantic orphan (a recoverable
    /// embedding of content the user believed was irreversibly destroyed).
    case crossKitVectorDeleteFailed(rowID: RowID, reason: String)

    /// The estate refused the verb because the drawer was ever accepted
    /// (LOCUSKIT_SPEC § S-3): an expunge of a drawer that is
    /// accepted now, carries operational bit 31, or has an accepted state in
    /// its audit trail. Nothing was written. Raised by `remap` from LocusKit's
    /// `disciplineViolation` whose reason is exactly
    /// `DrawerStore.everAcceptedExpungeRefusal`, so callers (the ARIA erase,
    /// community duplicate resolution) branch on this case, never on the
    /// refusal's text.
    case everAcceptedRefused(verb: String)

    /// The estate refused the verb with a LocusKit discipline violation other
    /// than the LocusKit S-3 ever-accepted refusal. `from` and `to` are LocusKit's raw
    /// belief states, carried unchanged. `reason` is display text from LocusKit;
    /// callers classify on the case and states, never on the reason.
    case disciplineViolation(verb: String, from: Int, to: Int, reason: String)

    public var description: String {
        switch self {
        case let .underlyingEstateFailure(verb, reason):
            return "verb '\(verb)' failed in underlying estate: \(reason)"
        case let .underlyingStorageFailure(verb, _, reason):
            return "verb '\(verb)' failed in underlying estate: \(reason)"
        case let .notSupportedByEstate(verb):
            return "verb '\(verb)' is not yet supported by the underlying estate"
        case let .rejectedByLexicon(verb, noun):
            return "verb '\(verb)' is not accepted on noun '\(noun)' by the AriaLexiconLib §7.2 acceptance matrix"
        case let .emptyReanchor(rowID):
            return "reanchor on row '\(rowID)' supplied none of toRoom, toWing, or toLattice"
        case let .expungeNotConfirmed(rowID):
            return "expunge on row '\(rowID)' requires confirmation=true"
        case let .crossKitVectorDeleteFailed(rowID, reason):
            return "expunge on row '\(rowID)' succeeded in storage but cross-kit vector delete failed: \(reason)"
        case let .everAcceptedRefused(verb):
            return "verb '\(verb)' refused by the estate: \(DrawerStore.everAcceptedExpungeRefusal)"
        case let .disciplineViolation(verb, from, to, reason):
            return "verb '\(verb)' failed in underlying estate: discipline violation (\(from)→\(to)): \(reason)"
        }
    }
}
