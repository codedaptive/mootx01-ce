// AriaV2GeniusLocusLensLowerAuthority+TrustData.swift — the trust synthesis wire payload.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib
import SubstrateML
import SubstrateTypes

extension AriaV2GeniusLocusLensLowerAuthority {
    /// Build the trust synthesis wire payload.
    ///
    /// `drawersByID` is the result of `RecipeTools.structuredDrawersByID` with an
    /// empty filterChain (the sensitivity gate). Rows absent from the map and
    /// provenance-gated rows (AriaV2RecallLensPrivacy.classify != .admissible)
    /// carry only the id field; admissible rows carry all dense fields
    /// (subject, bestSpan, eventTime).
    func trustData(
        _ output: TrustGroundedOutput,
        drawersByID: [String: Drawer]
    ) -> JSONValue {
        // Dense-row hydration: rankedIDs becomes an array of objects.
        // Map-absent and provenance-gated rows carry only {id};
        // admissible rows carry {id, subject, bestSpan, eventTime}.
        let rankedRows: JSONValue = .array(output.rankedIDs.map { id in
            let lowID = id.lowercased()
            // Hydration and the join share LocusID.key; lowercase is wire-only.
            guard let drawer = drawersByID[LocusID.key(id)] else {
                return .object(["id": .string(lowID)])
            }
            // Both the adjective axis (bits 6-11) and the provenance axis (bits 30-35)
            // decide whether dense fields are emitted. Map-absent rows handle the
            // adjective gate above; AriaV2RecallLensPrivacy.classify catches
            // provenance-gated rows here. Both emit the same sparse key set {id}
            // (indistinguishability rule).
            guard AriaV2RecallLensPrivacy.classify(drawer) == .admissible else {
                return .object(["id": .string(lowID)])
            }
            // Normalize, keep the first sentence and cut through the shared helper so both ports emit identical
            // values for subject-debt drawers and multiline content.
            let span = ResultComposer.truncateFirstSentence(drawer.content)
            return .object([
                "id": .string(lowID),
                "subject": .string(drawer.subject ?? ResultComposer.noSubjectMarker),
                "bestSpan": .string(span.isEmpty ? "-" : span),
                "eventTime": .string(ResultComposer.iso8601(drawer.eventTime)),
            ])
        })
        var data: [String: JSONValue] = [
            "context": .object([
                "summary": .string(output.context.summary),
                "patterns": .array(output.context.patterns.map(JSONValue.string)),
                "successRate": .double(Double(output.context.successRate)),
                "averageReward": .double(Double(output.context.averageReward)),
                "recommendations": .array(output.context.recommendations.map(JSONValue.string)),
                "keyInsights": .array(output.context.keyInsights.map(JSONValue.string)),
            ]),
            "rankedIDs": rankedRows,
            "highTrustCount": .integer(Int64(output.highTrustCount)),
        ]
        if let values = output.calibratedConfidences {
            data["calibratedConfidences"] = .array(values.map {
                .object([
                    "claimed": .double(Double($0.claimed)),
                    "calibrated": .double(Double($0.calibrated)),
                    "isCalibrated": .bool($0.isCalibrated),
                ])
            })
        }
        return .object(data)
    }
}
