import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// The access half of the publication guard both acceptance closures
    /// share. The staged artifact carries the facts with the source's
    /// adjective bitmap (sensitivity, exportability, trust and the flag bits
    /// 24-27) and its provenance as inference saw them (a re-stage may take
    /// only a new state field). Refuse when the source's
    /// identity or content kind changed, or when any of that access metadata
    /// changed since inference (a sensitivity, trust, exportability or
    /// provenance re-grade), so no artifact records a stale access policy. The
    /// state field is left out here: a source superseded or moved inside the
    /// active cluster during inference still publishes, re-staged from the
    /// guarded row (`guardVerdict`).
    static func sourceUnchangedSinceInference(_ guardSource: FactDerivationSourceGuard, _ source: Drawer) -> Bool {
        guardSource.sourceID == source.id
            && guardSource.contentKind == source.contentKind.rawValue
            && guardSource.adjectiveBitmap & ~stateFieldMask == source.adjectiveBitmap & ~stateFieldMask
            && guardSource.provenance == source.provenance
    }

    /// Two reads of one drawer agree on everything the guard protects except
    /// the state field: identity, the adjective bitmap outside bits 0-5 and
    /// the provenance bitmap.
    static func accessUnchanged(_ fresh: Drawer, since source: Drawer) -> Bool {
        fresh.id == source.id
            && fresh.adjectiveBitmap & ~stateFieldMask == source.adjectiveBitmap & ~stateFieldMask
            && fresh.provenance == source.provenance
    }

    /// What an acceptance closure decided about the guarded source row.
    enum GuardVerdict: Sendable, Equatable {
        case passed
        /// Access adjectives or provenance changed: refuse the source.
        case sourceChanged
        /// Only the state field moved, so the staged facts (normalized from
        /// this attempt's source read) would not match the rows the
        /// transaction stores: re-read, check the read against the inference
        /// snapshot and re-stage from it.
        case stateMoved
    }

    /// Carries a closure's verdict out of the `@Sendable` acceptance writer,
    /// with the result the attempt staged (discarded unless it was accepted
    /// or a fact names it).
    final class GuardVerdictBox: Sendable {
        private let state = OSAllocatedUnfairLock(initialState: GuardVerdict.passed)
        private let staged = OSAllocatedUnfairLock<String?>(initialState: nil)
        var value: GuardVerdict { state.withLock { $0 } }
        func set(_ verdict: GuardVerdict) { state.withLock { $0 = verdict } }
        var stagedResultID: String? { staged.withLock { $0 } }
        func recordStaged(_ resultID: String) { staged.withLock { $0 = resultID } }
    }

    /// The whole guard: identity, content kind and access first, then the
    /// state field as both sides normalize it onto a fact
    /// (`KGFact.normalizedAdjectiveBitmap`).
    static func guardVerdict(_ guardSource: FactDerivationSourceGuard, _ source: Drawer) -> GuardVerdict {
        guard sourceUnchangedSinceInference(guardSource, source) else { return .sourceChanged }
        guard KGFact.normalizedAdjectiveBitmap(forSource: guardSource.adjectiveBitmap)
            == KGFact.normalizedAdjectiveBitmap(forSource: source.adjectiveBitmap) else { return .stateMoved }
        return .passed
    }

    /// Publication attempts while only the source's state field keeps moving
    /// under the publication; past it the source is refused for this pass.
    static let stateMoveAttempts = 3
}
