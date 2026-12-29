extension JsonSeedFile {
    private static let factKeys: Set<String> =
        ["subject", "predicate", "object", "record_id"]

    static func parseFact(
        _ element: Any, index: Int, recordIDs: Set<String>
    ) throws -> JsonSeedFact {
        guard let object = element as? [String: Any] else {
            throw err("fact[\(index)]: must be a JSON object")
        }
        let at = "fact[\(index)]"
        if let unknown = object.keys.filter({ !factKeys.contains($0) }).sorted().first {
            throw err("\(at): unknown key \"\(unknown)\" — schema v1 fact keys are subject, predicate, object, record_id")
        }
        // Required-and-non-empty, in a fixed field order so the first
        // offender is deterministic.
        var fields: [String: String] = [:]
        for key in ["subject", "predicate", "object", "record_id"] {
            guard let value = object[key] as? String, !value.isEmpty else {
                throw err("\(at): \(key) is missing or empty")
            }
            fields[key] = value
        }
        let recordID = fields["record_id"]!
        guard recordIDs.contains(recordID) else {
            throw err("\(at): record_id \"\(recordID)\" does not resolve to a record id in this file")
        }
        return JsonSeedFact(
            subject: fields["subject"]!, predicate: fields["predicate"]!,
            object: fields["object"]!, recordID: recordID)
    }
}
