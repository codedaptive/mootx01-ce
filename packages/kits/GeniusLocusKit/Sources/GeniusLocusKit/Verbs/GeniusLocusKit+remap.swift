import Foundation
import MootProductIdentity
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
    // MARK: - Error remapping

    /// Translate an error caught from an estate verb dispatch into a
    /// `VerbError`. A `LocusKitError.notSupported` (or an
    /// `.invalidContent` whose message contains "not yet implemented")
    /// is normalised to `VerbError.notSupportedByEstate(verb:)` so callers
    /// see one case for any genuinely-unsupported dispatch. All nine ARIA
    /// verbs are live; this path remains the generic fallback for any verb
    /// whose dependency is unavailable. A `LocusKitError.disciplineViolation`
    /// whose reason is exactly `DrawerStore.everAcceptedExpungeRefusal` (LocusKit S-3,
    /// a drawer that was ever accepted) becomes the typed
    /// `VerbError.everAcceptedRefused(verb:)`. That LocusKit S-3 check runs first;
    /// every other discipline violation becomes `VerbError.disciplineViolation`
    /// with `from` and `to` carried unchanged as raw belief states and `reason`
    /// carried as display text. A PersistenceKit `StorageError` becomes
    /// `VerbError.underlyingStorageFailure(verb:class:reason:)` with its
    /// `errorClass` and its description. Every remaining error becomes
    /// `VerbError.underlyingEstateFailure(verb:reason:)`.
    ///
    /// `GeniusLocusKitError` cases (notably `.estateNotOpen` raised by
    /// `estate(for:)`) are passed through unchanged so callers can
    /// distinguish a stale handle from a verb-level fault.
    ///
    /// When `estateID` is non-empty and monitoring is enabled, emits a
    /// `geniuslocus.estate.verb_error` metric tagged with the verb name
    /// and estate id. Off-path cost is one Atomic<Bool>
    /// load (~1 ns) — no impact when monitoring is disabled.
    internal func remap(verb: String, estateID: String = "", error: Error) -> Error {
        reportVerbError(verb: verb, estateID: estateID)
        if let glkError = error as? GeniusLocusKitError {
            return glkError
        }
        // LocusKitError.notSupported is the canonical fail-loud path for
        // verbs whose dependencies are not yet implemented. Maps to
        // notSupportedByEstate so ARIA callers receive a typed, structured
        // error rather than an opaque underlyingEstateFailure.
        if let locusError = error as? LocusKitError,
           case .notSupported = locusError {
            return VerbError.notSupportedByEstate(verb: verb)
        }
        if let locusError = error as? LocusKitError,
           case .invalidContent(let detail) = locusError,
           detail.contains("not yet implemented") {
            return VerbError.notSupportedByEstate(verb: verb)
        }
        // S-3 (LOCUSKIT_SPEC § S-3): the reason is LocusKit's exported
        // constant, compared whole, so the refusal crosses the GLK boundary
        // as a type and no caller reads its text.
        if let locusError = error as? LocusKitError,
           case .disciplineViolation(_, _, let reason) = locusError,
           reason == DrawerStore.everAcceptedExpungeRefusal {
            return VerbError.everAcceptedRefused(verb: verb)
        }
        if let locusError = error as? LocusKitError,
           case .disciplineViolation(let from, let to, let reason) = locusError {
            return VerbError.disciplineViolation(verb: verb, from: from, to: to, reason: reason)
        }
        if let storageError = error as? StorageError {
            return VerbError.underlyingStorageFailure(
                verb: verb, class: storageError.errorClass, reason: "\(storageError)")
        }
        return VerbError.underlyingEstateFailure(verb: verb, reason: "\(error)")
    }
}
