// AriaV2GeniusLocusRecallLensAuthority+ProjectedMatch.swift — one lower-kit match before projection.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension AriaV2GeniusLocusRecallLensAuthority {
    struct ProjectedMatch: Sendable {
        let id: String
        let score: Double?
        let eventTime: String?
        let retrievalSource: String?
        let distilled: String?
        let representation: String?
        let tier: String?
        /// Estimator counts the distilled recipe carries per match: the full
        /// original content and the distilled text. Nil for every other
        /// operation.
        let originalTokenCount: Int64?
        let distilledTokenCount: Int64?
        /// The upstream match's span hit, cut into the row's span text
        /// (`AriaV2SpanText.rowText`). Nil for vague and selected-signal rows.
        let spanHit: SpanRerankHit?

        init(id: String, score: Double? = nil, eventTime: String? = nil,
             retrievalSource: String? = nil, distilled: String? = nil,
             representation: String? = nil, tier: String? = nil,
             originalTokenCount: Int64? = nil, distilledTokenCount: Int64? = nil,
             spanHit: SpanRerankHit? = nil) {
            self.id = id
            self.score = score
            self.eventTime = eventTime
            self.retrievalSource = retrievalSource
            self.distilled = distilled
            self.representation = representation
            self.tier = tier
            self.originalTokenCount = originalTokenCount
            self.distilledTokenCount = distilledTokenCount
            self.spanHit = spanHit
        }
    }
}
