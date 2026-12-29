extension ReceivedJSON {
    /// Every number position of every received document, as wire keys: real
    /// number fields, which must be a number literal of any form (rule 6). A
    /// `Double` or `Date` field added to a received type is added here.
    static func numberPositions(_ document: Document) -> [[Step]] {
        switch document {
        case .envelope:
            return []
        case .facts:
            return [[.anyIndex, .key("filedAt")]]
        case .canonicalFacts:
            let payload: [Step] = [.key("canonicalValues"), .anyKey, .key("template_payload")]
            return [[.key("facts"), .anyIndex, .key("filedAt")]]
                + ["confidence", "finder_confidence"].map { payload + [.key($0)] }
        case .latticeScore:
            return [[.key("scores"), .anyIndex, .key("rawScore")]]
        case .routingSelections, .templateSelection:
            return []
        }
    }
}
