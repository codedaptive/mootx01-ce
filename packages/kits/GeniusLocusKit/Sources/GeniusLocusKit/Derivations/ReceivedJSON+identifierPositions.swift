extension ReceivedJSON {
    /// The identifier fields of `KGFact`, as wire keys: ids, digests,
    /// extractor and schema names. Its text fields (`subject`, `predicate`,
    /// `object`, `evidenceQuote`, `searchProjection`) are not identifiers.
    private static let factIdentifiers = ["id", "sourceDrawerID", "sourceDigest", "addedBy", "foreignSourceKey",
        "foreignRecordID", "extractorProviderID", "extractorModelID", "extractorModelVersion", "extractionSchemaVersion",
        "searchProjectionVersion"]

    /// Every identifier position of every received document, as wire keys:
    /// string fields a receiver compares as identifiers, and string enums.
    /// A string field added to a received type is added here or, when it is
    /// text, to `textPositions` (`ReceivedDocumentPositionTests`).
    static func identifierPositions(_ document: Document) -> [[Step]] {
        switch document {
        case .envelope:
            return ["resultId", "resultDigest", "producerDeviceId", "packageId", "providerRecipeId", "qualityProfileId",
                    "outcome"].map { [.key($0)] }
                + ["taskId", "semanticRecipeId", "catalogId", "targetPolicyRevision"].map { [.key("workKey"), .key($0)] }
                + ["estateId", "sourceId", "contentDigest", "contextRevision"]
                    .map { [.key("workKey"), .key("sourceRevision"), .key($0)] }
                + ["artifactId", "kind", "digest"].map { [.key("artifactRefs"), .anyIndex, .key($0)] }
                + [[.key("coverage"), .key("requestedShapeIds"), .anyIndex]]
        case .facts:
            return factIdentifiers.map { [.anyIndex, .key($0)] }
        case .canonicalFacts:
            let value: [Step] = [.key("canonicalValues"), .anyKey]
            return factIdentifiers.map { [.key("facts"), .anyIndex, .key($0)] }
                + ["catalog_id", "catalog_digest", "shape_id", "predicate_id", "value_type", "temporal_precision",
                   "assertion_kind", "polarity", "modality"].map { value + [.key($0)] }
                + ["template", "variant", "parent", "sourceRowID", "libraryDigest"]
                    .map { value + [.key("template_payload"), .key($0)] }
                + [value + [.key("sourceAttributionProof"), .key("sourceDigest")]]
        case .latticeScore:
            // The property names are the wire keys: `packageID`, not `packageId`.
            return ["sourceRevision", "packageID", "providerRecipeID", "catalogID", "policyProfileID", "disposition"]
                .map { [.key($0)] }
                + [[.key("scores"), .anyIndex, .key("code")], [.key("scores"), .anyIndex, .key("scoreKind")],
                   [.key("coverage"), .key("coveredLabelIDs"), .anyIndex]]
        case .routingSelections:
            // Each selection's requested shapes. Element 0 is a nested reason,
            // which the grammar parse reads (see `textPositions`).
            return [[.index(1), .anyKey, .key("requestedShapeIds"), .anyIndex]]
        case .templateSelection:
            // The catalog id and the selected template ids.
            return [[.index(0)], [.index(1), .anyIndex]]
        }
    }
}
