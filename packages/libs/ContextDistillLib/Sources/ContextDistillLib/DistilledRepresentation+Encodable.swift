// Encodable conformance of DistilledRepresentation with the oracle key names.

import Foundation

// MARK: - DistilledRepresentation + Encodable

extension DistilledRepresentation: Encodable {
    /// Encoding key names match the oracle JSONL schema exactly (snake_case).
    public enum CodingKeys: String, CodingKey {
        case schemaVersion          = "schema_version"
        case converterVersion       = "converter_version"
        case rulesetVersion         = "ruleset_version"
        case converterID            = "converter_id"
        case sourceSHA256           = "source_sha256"
        case shape
        case spanOffsetUnit         = "span_offset_unit"
        case spanUTF8OffsetUnit     = "span_utf8_offset_unit"
        case selectedSourceSpans    = "selected_source_spans"
        case compactCore            = "compact_core"
        case appliedEnrichmentTrailer = "applied_enrichment_trailer"
        case aiText                 = "ai_text"
        case miningBody             = "mining_body"
        case metrics
        case selectionDetails       = "selection_details"
    }

    /// Encodes the representation.
    ///
    /// Primitive fields use the standard Codable path. The [String: Any] fields
    /// (shape, selectedSourceSpans, metrics, selectionDetails) go through
    /// JSONSerialization and then JSONAny, so Codable can encode them without
    /// external dependencies.
    ///
    /// NSNumber maps to Int when the value fits and to Double otherwise, so the
    /// numeric output matches a direct JSONSerialization write.
    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(schemaVersion,            forKey: .schemaVersion)
        try c.encode(converterVersion,         forKey: .converterVersion)
        try c.encode(rulesetVersion,           forKey: .rulesetVersion)
        try c.encode(converterID,              forKey: .converterID)
        try c.encode(sourceSHA256,             forKey: .sourceSHA256)
        try c.encode(spanOffsetUnit,           forKey: .spanOffsetUnit)
        try c.encode(spanUTF8OffsetUnit,       forKey: .spanUTF8OffsetUnit)
        try c.encode(compactCore,              forKey: .compactCore)
        try c.encode(appliedEnrichmentTrailer, forKey: .appliedEnrichmentTrailer)
        try c.encode(aiText,                   forKey: .aiText)
        try c.encode(miningBody,               forKey: .miningBody)

        let shapeData      = try JSONSerialization.data(withJSONObject: shape,              options: [.sortedKeys])
        let spansData      = try JSONSerialization.data(withJSONObject: selectedSourceSpans, options: [.sortedKeys])
        let metricsData    = try JSONSerialization.data(withJSONObject: metrics,             options: [.sortedKeys])
        let detailsData    = try JSONSerialization.data(withJSONObject: selectionDetails,    options: [.sortedKeys])

        let jsonDecoder = JSONDecoder()
        let shapeAny      = try jsonDecoder.decode(JSONAny.self, from: shapeData)
        let spansAny      = try jsonDecoder.decode([JSONAny].self, from: spansData)
        let metricsAny    = try jsonDecoder.decode(JSONAny.self, from: metricsData)
        let detailsAny    = try jsonDecoder.decode(JSONAny.self, from: detailsData)

        try c.encode(shapeAny,   forKey: .shape)
        try c.encode(spansAny,   forKey: .selectedSourceSpans)
        try c.encode(metricsAny, forKey: .metrics)
        try c.encode(detailsAny, forKey: .selectionDetails)
    }
}
