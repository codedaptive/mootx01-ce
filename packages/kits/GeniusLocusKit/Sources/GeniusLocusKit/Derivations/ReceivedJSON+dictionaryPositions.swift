extension ReceivedJSON {
    /// Every dictionary position of every received document, as wire keys. A
    /// dictionary field added to a received type, at any depth, is added here.
    static func dictionaryPositions(_ document: Document) -> [[Step]] {
        switch document {
        // DerivationResult.coverage (DerivationCoverage).coveredRangesByShape.
        case .envelope: [[.key("coverage"), .key("coveredRangesByShape")]]
        // `[KGFact]`: KGFact is a struct with no dictionary field.
        case .facts: []
        // ReceivedCanonicalFacts.canonicalValues, and each value's
        // CanonicalFactValue.templatePayload (wire `template_payload`).fields.
        case .canonicalFacts:
            [[.key("canonicalValues")], [.key("canonicalValues"), .anyKey, .key("template_payload"), .key("fields")]]
        // LatticeScoreResult has no dictionary field.
        case .latticeScore: []
        // Element 1 is the selections map; each value is a DerivationCoverage.
        case .routingSelections: [[.index(1)], [.index(1), .anyKey, .key("coveredRangesByShape")]]
        // (catalog, ids, SourceByteRange): no dictionary.
        case .templateSelection: []
        }
    }
}
