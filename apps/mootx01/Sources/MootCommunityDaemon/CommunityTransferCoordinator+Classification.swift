// CommunityTransferCoordinator+Classification.swift
// Read-only classification of an import seed file's records.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit

extension CommunityTransferCoordinator {
    // MARK: - Import classification

    /// Per-record classification result from classifyImportFile.
    struct ClassificationResult {
        var candidateCount: Int = 0
        var recognizedCount: Int = 0  // valid schema AND lineage not in occupied set
        var duplicateCount: Int = 0   // lineage already in occupied set
        var invalidCount: Int = 0     // schema validation failure
        var conflictCount: Int = 0    // intra-file duplicate ID
        var policyExclusionCount: Int = 0
        var formatValid: Bool = true  // false if format is unrecognized
    }

    /// Classify each record in a seed file without mutating the estate.
    ///
    /// Strategy:
    ///   1. Parse the raw JSON and extract the records array.
    ///   2. For each record: check for intra-file ID conflicts, validate
    ///      the record schema (by probing a minimal wrapper), and check
    ///      if its lineage is already in the estate.
    ///   3. Count per category.
    ///
    /// No estate writes occur. The probe uses JsonSeedFile.parse on a
    /// single-record wrapper to leverage the existing validation logic.
    ///
    /// - Parameter now: the plan's dispatch instant (GENIUSLOCUSKIT_SPEC I-8);
    ///   each record's probe parse runs at it.
    func classifyImportFile(at url: URL, occupied: Set<UUID>, now: Date) throws -> ClassificationResult {
        let data = try Data(contentsOf: url)

        // Attempt to detect and parse as a MOOT JSON seed file.
        guard let parsed = try? JSONSerialization.jsonObject(with: data),
              let root = parsed as? [String: Any],
              let fv = root["format_version"] as? Int,
              fv == 1 else {
            // Not a recognized MOOT JSON file — count the whole file as one invalid entry.
            var r = ClassificationResult()
            r.invalidCount = 1
            r.formatValid = false
            return r
        }

        let recordsRaw = (root["records"] as? [Any]) ?? []
        var result = ClassificationResult()
        result.candidateCount = recordsRaw.count
        var seenIDs: Set<String> = []

        for element in recordsRaw {
            guard let obj = element as? [String: Any],
                  let id = obj["id"] as? String, !id.isEmpty else {
                // Record is not an object or has no valid id — schema failure.
                result.invalidCount += 1
                continue
            }
            // Intra-file duplicate ID.
            if seenIDs.contains(id) {
                result.conflictCount += 1
                continue
            }
            seenIDs.insert(id)

            // Check estate duplicate (lineage already occupied).
            let lineage = DrawerMapping.lineageID(forStableSourceKey: id)
            if occupied.contains(lineage) {
                result.duplicateCount += 1
                continue
            }

            // Validate this record by wrapping it in a minimal seed file
            // and probing JsonSeedFile.parse (which is the authoritative validator).
            // This does NOT mutate the estate — it's a pure in-memory parse.
            let probeDict: [String: Any] = [
                "format_version": 1,
                "name": "classification-probe",
                "records": [element],
                "facts": [Any](),
                "tunnels": [Any](),
            ]
            if let probeData = try? JSONSerialization.data(withJSONObject: probeDict),
               (try? JsonSeedFile.parse(data: probeData, limits: .default, now: now)) != nil {
                // Schema-valid and not a duplicate — recognized.
                result.recognizedCount += 1
            } else {
                result.invalidCount += 1
            }
        }
        return result
    }
}
