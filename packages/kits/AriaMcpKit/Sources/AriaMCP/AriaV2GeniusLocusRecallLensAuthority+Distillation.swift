// AriaV2GeniusLocusRecallLensAuthority+Distillation.swift — distilled recall's savings and capabilities.distillation.

import AriaMCPWire
import CognitionKit
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib

extension AriaV2GeniusLocusRecallLensAuthority {
    /// Sum the per-match estimator counts over the rows this response actually
    /// emits with a distilled body, joined to the matches by id. A row whose
    /// body the privacy projection withheld (restricted, secret or unknown
    /// provenance) or whose drawer is unavailable counts on neither side, so
    /// the published figure covers the payload as sent after the row cap
    /// (ARIA_MCP_SPEC.md §8.9 Structured results). Zero rows measure
    /// as zero on both sides.
    func distilledSavings(shown: [ProjectedMatch], rows: [CandidateRowData]) -> DistilledSavings {
        let emittedWithBody = Set(rows.filter { $0.distilled != nil }.map(\.id))
        var originalTokens: Int64 = 0
        var distilledTokens: Int64 = 0
        for match in shown where emittedWithBody.contains(match.id) {
            originalTokens += match.originalTokenCount ?? 0
            distilledTokens += match.distilledTokenCount ?? 0
        }
        // Skim is not applied on this surface today; the key stays absent.
        return DistilledSavings.measure(
            originalTokens: originalTokens, distilledTokens: distilledTokens, skimOmittedTokens: nil)
    }

    /// Insert `capabilities.distillation` into a structured S1 object, creating
    /// the `capabilities` object when the control signals produced none.
    static func insertingDistillation(_ savings: DistilledSavings, into data: JSONValue) -> JSONValue {
        var object = data.objectValue ?? [:]
        var capabilities = object["capabilities"]?.objectValue ?? [:]
        capabilities["distillation"] = distillationValue(savings)
        object["capabilities"] = .object(capabilities)
        return .object(object)
    }

    /// Hand-encoded `DistilledSavings` wire object (not Codable, so the keys stay
    /// fixed on the wire). The `skim` key is present only when skim was applied.
    private static func distillationValue(_ savings: DistilledSavings) -> JSONValue {
        var object: [String: JSONValue] = [
            "returnedTokens": .integer(savings.returnedTokens),
            "originalTokens": .integer(savings.originalTokens),
            "savedTokens": .integer(savings.savedTokens),
            "savedPercent": .integer(savings.savedPercent),
            "estimated": .bool(savings.estimated),
            "estimator": .string(savings.estimator),
            "display": .string(savings.display),
        ]
        if let skim = savings.skim {
            object["skim"] = .object(["omittedTokens": .integer(skim.omittedTokens)])
        }
        return .object(object)
    }
}
