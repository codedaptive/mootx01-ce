// DistillationPipeline+DefaultExtractor.swift
//
// The test feature extractor of `DistillationPipeline` (DistillationPipeline.swift).

import Foundation
import SubstrateTypes
import ContextDistillLib

extension DistillationPipeline {
    /// Capitalization-heuristic feature extractor for testing.
    ///
    /// Extracts ENT features: words starting with an uppercase letter that are
    /// not the first word of the text (to avoid treating sentence-initial words
    /// as named entities). Returns empty for non-entity feature types.
    public static let defaultExtractor: FeatureExtractor = { text, featureType in
        guard featureType == .entity else { return [] }
        var results: [ExtractedFeature] = []
        let words = text.split(separator: " ")
        for (i, word) in words.enumerated() {
            guard i > 0,
                  let firstChar = word.first, firstChar.isUppercase,
                  word.count > 1 else { continue }
            let trimmed = word.trimmingCharacters(in: .punctuationCharacters)
            guard !trimmed.isEmpty else { continue }
            results.append(ExtractedFeature(type: .entity, value: trimmed, docFrequency: 0))
        }
        return results
    }
}
