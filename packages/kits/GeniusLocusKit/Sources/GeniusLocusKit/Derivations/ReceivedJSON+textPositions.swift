extension ReceivedJSON {
    /// The text fields of `KGFact`, as wire keys: free text a receiver
    /// compares as UTF-8 bytes, never as an identifier.
    private static let factTexts = ["subject", "predicate", "object", "evidenceQuote", "searchProjection"]

    /// Every text position of every received document, as wire keys: string
    /// fields that hold free text, which must be a string of any content
    /// (rule 6). A string field added to a received type is added here or to
    /// `identifierPositions`.
    static func textPositions(_ document: Document) -> [[Step]] {
        switch document {
        case .envelope:
            // A reason body; its `qualified-routing-v3:` and `template-selection-v1:` bodies are their own documents.
            return [[.key("coverage"), .key("reason")]]
        case .facts:
            return factTexts.map { [.anyIndex, .key($0)] }
        case .canonicalFacts:
            let value: [Step] = [.key("canonicalValues"), .anyKey]
            return factTexts.map { [.key("facts"), .anyIndex, .key($0)] }
                + ["normalized_value", "attribution"].map { value + [.key($0)] }
                + ["conversationDate", "speaker"].map { value + [.key("template_payload"), .key($0)] }
                + [value + [.key("template_payload"), .key("fields"), .anyKey],
                   value + [.key("sourceAttributionProof"), .key("speaker")]]
        case .latticeScore:
            return []
        // Each selection's coverage reason. Element 0 is not here: a writer
        // puts null there for "no exclusion reason", and the grammar parse
        // (`ExclusionReason.parse`) checks its form.
        case .routingSelections:
            return [[.index(1), .anyKey, .key("reason")]]
        case .templateSelection:
            return []
        }
    }
}
