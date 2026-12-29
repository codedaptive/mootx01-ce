import Foundation

/// TransferScratch's seed files: MOOT JSON seeds written under its layout directory.
extension TransferScratch {
    /// Write a minimal valid MOOT JSON seed file with `recordCount` records.
    ///
    /// Each record has a unique id and all required fields. Passing explicit `ids`
    /// pins the record IDs (for duplicate-detection tests).
    public func writeSeedFile(
        recordCount: Int,
        prefix: String = "rec",
        ids: [String]? = nil
    ) throws -> URL {
        let url = layoutURL.appendingPathComponent("\(prefix)-seed-\(UUID().uuidString).json")
        var records: [[String: Any]] = []
        for i in 0..<recordCount {
            let id = ids?[i] ?? "\(prefix)-\(i)-\(UUID().uuidString)"
            records.append([
                "id": id,
                "content": "Transfer test record \(i) for \(prefix)",
                "event_time": "2026-01-01T00:00:00Z",
                "room": "inbox",
                "kind": "prose",
                "sensitivity": "normal",
                "exportability": "private",
            ])
        }
        let doc: [String: Any] = [
            "format_version": 1,
            "name": "test-seed-\(prefix)",
            "records": records,
            "facts": [] as [Any],
            "tunnels": [] as [Any],
        ]
        let data = try JSONSerialization.data(withJSONObject: doc)
        try data.write(to: url)
        return url
    }

    /// Write a seed file mixing valid, duplicate, and invalid records.
    ///
    /// - Parameters:
    ///   - validCount: complete records with all required fields
    ///   - invalidCount: records missing the required "room" field
    ///   - duplicateIDs: IDs to include as duplicates (same ids already in estate)
    public func writeMixedSeedFile(
        validCount: Int,
        invalidCount: Int,
        duplicateIDs: [String] = []
    ) throws -> URL {
        var records: [[String: Any]] = []
        // Valid records (all required fields present).
        for i in 0..<validCount {
            records.append([
                "id": "valid-\(i)-\(UUID().uuidString)",
                "content": "Valid content \(i)",
                "event_time": "2026-01-01T00:00:00Z",
                "room": "inbox",
                "kind": "prose",
                "sensitivity": "normal",
                "exportability": "private",
            ])
        }
        // Duplicate records: same IDs as records already committed to the estate.
        for dupID in duplicateIDs {
            records.append([
                "id": dupID,
                "content": "Duplicate content (same id as estate record)",
                "event_time": "2026-01-01T00:00:00Z",
                "room": "inbox",
                "kind": "prose",
                "sensitivity": "normal",
                "exportability": "private",
            ])
        }
        // Invalid records (missing required "room" field → fails schema validation).
        for i in 0..<invalidCount {
            records.append([
                "id": "invalid-\(i)-\(UUID().uuidString)",
                "content": "Invalid — missing room field",
                "event_time": "2026-01-01T00:00:00Z",
                "kind": "prose",
                "sensitivity": "normal",
                "exportability": "private",
                // "room" intentionally absent
            ])
        }
        let doc: [String: Any] = [
            "format_version": 1,
            "name": "mixed-seed",
            "records": records,
            "facts": [] as [Any],
            "tunnels": [] as [Any],
        ]
        let url = layoutURL.appendingPathComponent("mixed-\(UUID().uuidString).json")
        let data = try JSONSerialization.data(withJSONObject: doc)
        try data.write(to: url)
        return url
    }
}
