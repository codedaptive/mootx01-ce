// G-16 oracle parity: trailer, digest, term, occurrence, shape and scanner-marker sections. Helpers: TestSupport+G16.swift.

import Foundation
import Testing
@testable import ContextDistillLib

// MARK: - Tests, one per section

@Test("G-16 trailer")
func g16Trailer() throws {
    try checkTrailerProjection("trailer")
}

@Test("G-16 entity_non_name")
func g16EntityNonName() throws {
    try checkTrailerProjection("entity_non_name")
}

@Test("G-16 split_enrichment")
func g16SplitEnrichment() throws {
    let section = "split_enrichment"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        let parts = splitEnrichment(input)
        g16Check(section, name, actual: ["body": parts.body, "trailer": parts.trailer], expected: expected)
    }
}

@Test("G-16 estimate_tokens")
func g16EstimateTokens() throws {
    let section = "estimate_tokens"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        g16Check(section, name, actual: estimateTokens(input), expected: expected)
    }
}

@Test("G-16 normalized_terms")
func g16NormalizedTerms() throws {
    let section = "normalized_terms"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        g16Check(section, name, actual: normalizedTerms(input), expected: expected)
    }
}

@Test("G-16 source_occurrences")
func g16SourceOccurrences() throws {
    let section = "source_occurrences"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? [String: String],
              let source = input["source"], let value = input["value"],
              let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        let scalars = Array(source.unicodeScalars)
        let actual: [[String: Any]] = sourceOccurrences(scalars: scalars, value: value).map { span -> [String: Any] in
            ["start": span.start, "end": span.end, "text": g16Slice(scalars, span.start, span.end)]
        }
        g16Check(section, name, actual: actual, expected: expected)
    }
}

@Test("G-16 shape")
func g16Shape() throws {
    let section = "shape"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        // asDict carries primary, labels, scores, features and confidence_margin.
        g16Check(section, name, actual: ContextShape.classify(input).asDict(), expected: expected)
    }
}

@Test("G-16 revision_marker")
func g16RevisionMarker() throws {
    let section = "revision_marker"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        // The first match stands for the oracle's single search result.
        let scalars = Array(input.unicodeScalars)
        let matches = revisionMarkerREFinditer(scalars)
        var actual: [String: Any] = ["matched": !matches.isEmpty]
        if let first = matches.first {
            actual["span"] = [first.start, first.end]
            actual["text"] = g16Slice(scalars, first.start, first.end)
        } else {
            actual["span"] = NSNull()
            actual["text"] = NSNull()
        }
        g16Check(section, name, actual: actual, expected: expected)
    }
}
