// AriaV2RecallLensPrivacy.swift — the v2 provenance-sensitivity gate.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// V2-only provenance-sensitivity gate. `Drawer.sensitivity` is LocusKit's
/// neutral decode and reads an undeclared raw as normal; a public v2
/// projection instead uses the fail-closed decode before the composer sees
/// body data.
enum AriaV2RecallLensPrivacy {
    /// Three-way verdict on whether and how a drawer's body may be presented.
    /// Call sites switch on the verdict rather than on the sensitivity tier.
    enum Verdict: Equatable {
        case admissible
        case restricted
        case secret
    }

    /// Classify a drawer by `Sensitivity.failClosed(provenance:)`: normal or
    /// elevated → admissible; restricted → restricted; secret → secret. The
    /// decode reads every undeclared raw (8, 63, ...) as secret
    /// (LOCUSKIT_SPEC:1261), so an undeclared drawer is presented exactly as
    /// a secret one.
    static func classify(_ drawer: Drawer) -> Verdict {
        switch Sensitivity.failClosed(provenance: drawer.provenance) {
        case .normal, .elevated: return .admissible
        case .restricted:        return .restricted
        case .secret:            return .secret
        }
    }

    struct Projection: Equatable {
        let subject: String?
        let bestSpan: String?
        let sscFacts: String?
        let distilled: String?
        let representation: String?
    }

    static func project(
        drawer: Drawer, subject: String?, bestSpan: String?, sscFacts: String?,
        distilled: String?, representation: String?
    ) -> Projection {
        switch classify(drawer) {
        case .admissible:
            return .init(subject: subject, bestSpan: bestSpan, sscFacts: sscFacts,
                         distilled: distilled, representation: representation)
        case .restricted:
            return .init(subject: ResultComposer.restrictedMarker, bestSpan: nil,
                         sscFacts: nil, distilled: nil, representation: nil)
        case .secret:
            return .init(subject: ResultComposer.secretMarker, bestSpan: nil,
                         sscFacts: nil, distilled: nil, representation: nil)
        }
    }

    /// A filtered, unavailable, or withdrawn drawer has no admissible source
    /// body. In particular, never preserve an inline distillate from the
    /// pre-hydration match in this opaque fallback row.
    static func unavailableRow(
        id: String, eventTime: String, score: Double?, retrievalSource: String?, tier: String?,
        discardedDistilled _: String?, discardedRepresentation _: String?
    ) -> CandidateRowData {
        .init(id: id, eventTime: eventTime, score: score,
              retrievalSource: retrievalSource, tier: tier)
    }
}
