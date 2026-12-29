// AriaV2LensLower.swift — the lens lower roster, context and refusal.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// Direct typed lower bindings for the lenses whose engines already expose
/// stable result values.  This is intentionally unadvertised: selected-surface
/// admission remains owned elsewhere.
public enum AriaV2LensLower {
    public static let supported: Set<AriaV2RecallLensOperation> = [
        .lensKeystones, .lensConstellation, .lensFreeAssociation, .lensBias, .lensCohesion,
        .lensThemeWeather, .lensLatentThemes, .lensDrift, .lensTrustSynthesis,
        .lensPartialCue, .lensAnticipate,
        .lensNodeMotion, .lensContradiction, .lensSuccessors, .lensOverlap, .lensDivergence,
        .lensAssociations, .lensConcepts, .lensApriori, .lensMoment, .lensRhythm,
        .lensPrecedence, .lensComplexity,
    ]

    public struct Context: Sendable {
        public let estateID: UUID
        public let now: Date
        /// The caller's already-authorized read scope.  Engines retain this
        /// frame rather than reconstructing an unscoped estate recall.
        public let authorizationFrame: RecallFrame
        /// The stable provider supplies its verified policy explicitly for
        /// aggregate projections that otherwise do not consume a drawer frame.
        /// Nil keeps the selected-public v2 path unchanged.
        public let maximumSensitivity: AdjectiveSensitivity?
        public let exportableOnly: Bool
        /// Comparison estates the host has separately authorized for this
        /// request.  The lower adapter cannot open a peer from an opaque UUID.
        /// The production dispatcher fills this from its registered estates
        /// only; an id absent from the map, or the serving estate's own id,
        /// is refused as `lens_unavailable`.
        public let comparisonHandles: [UUID: EstateHandle]

        public init(
            estateID: UUID,
            now: Date,
            authorizationFrame: RecallFrame = .init(filterChain: []),
            maximumSensitivity: AdjectiveSensitivity? = nil,
            exportableOnly: Bool = false,
            comparisonHandles: [UUID: EstateHandle] = [:]
        ) {
            self.estateID = estateID
            self.now = now
            self.authorizationFrame = authorizationFrame
            self.maximumSensitivity = maximumSensitivity
            self.exportableOnly = exportableOnly
            self.comparisonHandles = comparisonHandles
        }
    }

    public enum Failure: Error, Sendable {
        case refusal(AriaV2OperationalRefusal)
    }

    public static func refusal(_ message: String) -> Failure {
        .refusal(.init(code: "lens_unavailable", message: message, retryable: false))
    }
}
