extension ReceivedJSON {
    /// The `start` and `end` of every range in a `DerivationCoverage` at `path`.
    private static func coverageRanges(at path: [Step]) -> [[Step]] {
        ["start", "end"].flatMap { field -> [[Step]] in
            [path + [.key("coveredRangesByShape"), .anyKey, .anyIndex, .key(field)],
             path + [.key("omittedRanges"), .anyIndex, .key(field)]]
        }
    }

    /// The integer fields of `KGFact`, as wire keys. `filedAt` is a real
    /// number (reference-date seconds), not an integer: a number position.
    private static let factIntegers = ["evidenceStart", "evidenceEnd", "evidenceStartUTF8Byte", "evidenceEndUTF8Byte",
        "adjectiveBitmap", "operationalBitmap", "provenanceBitmap", "templateBitmap"]

    /// Every integer position of every received document, as wire keys. An
    /// integer field added to a received type is added here.
    static func integerPositions(_ document: Document) -> [[Step]] {
        switch document {
        case .envelope:
            return [[.key("createdAt")]]
                + ["contractVersion", "byteCount", "partCount"].map { [.key("artifactRefs"), .anyIndex, .key($0)] }
                + ["start", "end"].flatMap { field -> [[Step]] in
                    [[.key("coverage"), .key("coveredRangesByShape"), .anyKey, .anyIndex, .key(field)],
                     [.key("coverage"), .key("omittedRanges"), .anyIndex, .key(field)]]
                }
        case .facts:
            return factIntegers.map { [.anyIndex, .key($0)] }
        case .canonicalFacts:
            let value: [Step] = [.key("canonicalValues"), .anyKey]
            let spans = ["headerSpan", "evidenceSpan"].flatMap { span in
                ["start", "end", "startUtf8Byte", "endUtf8Byte"]
                    .map { value + [.key("sourceAttributionProof"), .key(span), .key($0)] }
            }
            return factIntegers.map { [.key("facts"), .anyIndex, .key($0)] }
                + [value + [.key("payload_version")], value + [.key("template_payload"), .key("bit")]] + spans
        case .latticeScore:
            return [[.key("coverage"), .key("requestedLabels")]]
        case .routingSelections:
            return coverageRanges(at: [.index(1), .anyKey])
        case .templateSelection:
            return [[.index(2), .key("start")], [.index(2), .key("end")]]
        }
    }
}
