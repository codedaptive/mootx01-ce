import Foundation

// MARK: - Codable

/// Custom Codable conformance.
extension Drawer: Codable {

    private enum CodingKeys: String, CodingKey {
        case id, lineageID, content, parentNodeId
        case sourceFile, chunkIndex, addedBy, filedAt, eventTime
        case embeddingModelID, tombstonedAt, removedByBatch
        case provenance, adjectiveBitmap, operationalBitmap
        case udcCode, udcFacets, wikidataQID, wikidataQidsSecondary
        case sscFacts
        case subject, subjectPipelineVersion, subjectAt
        // Keys of retired fields (`adornment`, the five `distilled*` keys)
        // are absent on purpose: a payload still carrying them decodes with
        // those keys ignored (no decodeIfPresent call = key not consumed,
        // tolerated by Codable).
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        lineageID = try c.decode(UUID.self, forKey: .lineageID)
        content = try c.decode(String.self, forKey: .content)
        parentNodeId = try c.decode(String.self, forKey: .parentNodeId)
        sourceFile = try c.decodeIfPresent(String.self, forKey: .sourceFile)
        chunkIndex = try c.decodeIfPresent(Int.self, forKey: .chunkIndex)
        addedBy = try c.decode(String.self, forKey: .addedBy)
        filedAt = try c.decode(Date.self, forKey: .filedAt)
        eventTime = try c.decodeIfPresent(Date.self, forKey: .eventTime) ?? filedAt
        embeddingModelID = try c.decode(String.self, forKey: .embeddingModelID)
        tombstonedAt = try c.decodeIfPresent(Date.self, forKey: .tombstonedAt)
        removedByBatch = try c.decodeIfPresent(String.self, forKey: .removedByBatch)
        provenance = try c.decodeIfPresent(Int64.self, forKey: .provenance) ?? 0
        adjectiveBitmap = try c.decodeIfPresent(Int64.self, forKey: .adjectiveBitmap) ?? 0
        operationalBitmap = try c.decodeIfPresent(Int64.self, forKey: .operationalBitmap) ?? 0
        udcCode = try c.decodeIfPresent(String.self, forKey: .udcCode) ?? ""
        udcFacets = try c.decodeIfPresent(String.self, forKey: .udcFacets)
        wikidataQID = try c.decodeIfPresent(String.self, forKey: .wikidataQID)
        wikidataQidsSecondary = try c.decodeIfPresent(String.self, forKey: .wikidataQidsSecondary)
        // decodeIfPresent: a payload without ssc_facts decodes with nil facts,
        // which reads as "needs facts".
        sscFacts = try c.decodeIfPresent(String.self, forKey: .sscFacts)
        // Subject trio: decodeIfPresent, so a payload without the trio decodes
        // with nil subjects (missing = truthful).
        subject = try c.decodeIfPresent(String.self, forKey: .subject)
        subjectPipelineVersion = try c.decodeIfPresent(String.self, forKey: .subjectPipelineVersion)
        subjectAt = try c.decodeIfPresent(Date.self, forKey: .subjectAt)
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(id, forKey: .id)
        try c.encode(lineageID, forKey: .lineageID)
        try c.encode(content, forKey: .content)
        try c.encode(parentNodeId, forKey: .parentNodeId)
        try c.encodeIfPresent(sourceFile, forKey: .sourceFile)
        try c.encodeIfPresent(chunkIndex, forKey: .chunkIndex)
        try c.encode(addedBy, forKey: .addedBy)
        try c.encode(filedAt, forKey: .filedAt)
        try c.encode(eventTime, forKey: .eventTime)
        try c.encode(embeddingModelID, forKey: .embeddingModelID)
        try c.encodeIfPresent(tombstonedAt, forKey: .tombstonedAt)
        try c.encodeIfPresent(removedByBatch, forKey: .removedByBatch)
        try c.encode(provenance, forKey: .provenance)
        try c.encode(adjectiveBitmap, forKey: .adjectiveBitmap)
        try c.encode(operationalBitmap, forKey: .operationalBitmap)
        try c.encode(udcCode, forKey: .udcCode)
        try c.encodeIfPresent(udcFacets, forKey: .udcFacets)
        try c.encodeIfPresent(wikidataQID, forKey: .wikidataQID)
        try c.encodeIfPresent(wikidataQidsSecondary, forKey: .wikidataQidsSecondary)
        try c.encodeIfPresent(sscFacts, forKey: .sscFacts)
        try c.encodeIfPresent(subject, forKey: .subject)
        try c.encodeIfPresent(subjectPipelineVersion, forKey: .subjectPipelineVersion)
        try c.encodeIfPresent(subjectAt, forKey: .subjectAt)
    }
}
