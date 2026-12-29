import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

/// Decoding a data-mobility tool call into its typed request: one switch
/// over every tool, each case checking its own arguments.
extension AriaV2DataMobilityRequest {
    public static func decode(tool: String, arguments: JSONValue) throws -> Self {
        switch tool {
        case "moot_reindex":
            let d = try decoder(arguments, ["estate_id", "scope", "wing_id", "lanes"])
            let scope = try d.optionalString("scope")
            let lanes = try d.optionalString("lanes")
            let wingID = try d.optionalUUID("wing_id")
            guard ["estate", "wing"].contains(scope ?? "estate") else { throw invalid("scope", "scope must be estate or wing.") }
            guard ["all", "dense"].contains(lanes ?? "all") else { throw invalid("lanes", "lanes must be all or dense.") }
            guard (scope == "wing") == (wingID != nil) else { throw invalid("wing_id", "wing_id is required exactly when scope is wing.") }
            return .reindex(estateID: try d.optionalUUID("estate_id"), scope: scope, wingID: wingID, lanes: lanes)
        case "moot_reclassify_fdc":
            let d = try decoder(arguments, ["estate_id", "apply", "mode", "limit", "selections"])
            let apply = try d.optionalBoolean("apply") ?? false
            // mode is matched case-insensitively with surrounding whitespace
            // ignored, so capitalisation and padding do not refuse a call.
            // An unrecognised value is a refusal, not a silent fallback.
            // Canonical form is preserved: "all", "scorer" or "suspectOnly";
            // an omitted mode stays nil so the reply can tell it was omitted.
            let modeStr: String?
            if let raw = try d.optionalString("mode") {
                switch raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
                case "all": modeStr = "all"
                case "scorer": modeStr = "scorer"
                case "suspectonly": modeStr = "suspectOnly"
                default:
                    throw invalid("mode", "mode must be \"suspectOnly\", \"all\", or \"scorer\".")
                }
            } else {
                modeStr = nil
            }
            // limit: 1...50000. Compare as Int64 to avoid unguarded narrowing trap.
            let limit: Int?
            if let rawLimit = try d.optionalInteger("limit") {
                guard rawLimit >= 1 && rawLimit <= 50_000 else {
                    throw invalid("limit", "limit must be between 1 and 50000.")
                }
                limit = Int(rawLimit)
            } else {
                limit = nil
            }
            if modeStr == "scorer" {
                let values = try optionalArray(d, "selections") ?? []
                guard values.count <= 25 else { throw invalid("selections", "At most 25 selections are allowed.") }
                let selections = try values.map { value -> LatticeApplyRequest in
                    guard let object = value.objectValue,
                          AriaV2ArgumentDecoder.declaresExactly(object.keys, ["source_id", "result_id", "source_revision_digest"]),
                          let sourceID = object["source_id"]?.stringValue, !sourceID.isEmpty,
                          let resultID = object["result_id"]?.stringValue, !resultID.isEmpty,
                          let digest = object["source_revision_digest"]?.stringValue, !digest.isEmpty else {
                        throw invalid("selections", "Each selection needs source_id, result_id, and source_revision_digest.")
                    }
                    return LatticeApplyRequest(resultID: resultID, sourceID: sourceID,
                        expectedSourceRevisionDigest: digest)
                }
                if apply && selections.isEmpty { throw invalid("selections", "Explicit selections are required to apply.") }
                return .reclassifyFDCScorer(estateID: try d.optionalUUID("estate_id"),
                    apply: apply, limit: limit, selections: selections)
            }
            guard try optionalArray(d, "selections") == nil else {
                throw invalid("selections", "Selections require mode=scorer.")
            }
            return .reclassifyFDC(
                estateID: try d.optionalUUID("estate_id"),
                apply: apply,
                mode: modeStr,
                limit: limit)
        case "moot_palace_import":
            let d = try decoder(arguments, ["palace_path", "mode", "estate_id", "topics"])
            // Case-insensitive and whitespace-tolerant: "FOREGROUND ", "Background", etc.
            // ImportMode.rawValue is already lowercase, so trim + lowercase before
            // init(rawValue:) handles any capitalisation or surrounding whitespace.
            let raw = (try d.optionalString("mode") ?? ImportMode.foreground.rawValue)
                .trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
            guard let mode = ImportMode(rawValue: raw) else { throw invalid("mode", "mode must be foreground or background.") }
            return .palaceImport(path: try text(d, "palace_path"), mode: mode, estateID: try d.optionalUUID("estate_id"), topics: try topicsMode(d))
        case "moot_json_import":
            let d = try decoder(arguments, ["path", "estate_id", "return_id_map", "topics"])
            let returnIDMap = try d.optionalBoolean("return_id_map") ?? false
            return .jsonImport(path: try text(d, "path"), estateID: try d.optionalUUID("estate_id"), returnIDMap: returnIDMap, topics: try topicsMode(d))
        case "moot_file_dataset":
            let d = try decoder(arguments, ["name", "location", "columns", "rows", "csv_path", "wing", "sensitivity", "estate_id"])
            let columns = try optionalArray(d, "columns"); let rows = try optionalArray(d, "rows")
            let csv = try d.optionalString("csv_path")
            guard rows != nil || csv != nil else { throw invalid("rows|csv_path", "Provide inline rows or csv_path.") }
            guard !(rows != nil && csv != nil) else { throw invalid("rows|csv_path", "Provide exactly one of rows or csv_path.") }
            let sensitivity = try d.optionalString("sensitivity")
            if let sensitivity, !["normal", "elevated", "restricted", "secret"].contains(sensitivity) {
                throw invalid("sensitivity", "sensitivity must be normal, elevated, restricted, or secret.")
            }
            return .fileDataset(name: try text(d, "name"), location: try text(d, "location"), columns: columns, rows: rows, csvPath: csv, wing: try d.optionalString("wing"), sensitivity: sensitivity, estateID: try d.optionalUUID("estate_id"))
        case "moot_dataset_query":
            let d = try decoder(arguments, ["dataset_id", "where", "order_by", "limit", "columns", "estate_id"])
            let limit = try d.optionalInteger("limit").map(Int.init)
            if let limit, limit < 1 || limit > 1_000 { throw invalid("limit", "limit must be between 1 and 1000.") }
            let whereClause = try optionalObject(d, "where")
            if let whereClause {
                var nodeCount = 0
                try validateDatasetPredicate(whereClause, depth: 1, nodeCount: &nodeCount, path: "where")
            }
            let orderBy = try optionalArray(d, "order_by")
            if let orderBy { try validateDatasetOrder(orderBy) }
            let columns = try optionalStringArray(d, "columns")
            return .datasetQuery(datasetID: try d.requireUUID("dataset_id"), whereClause: whereClause, orderBy: orderBy, limit: limit, columns: columns?.map(JSONValue.string), estateID: try d.optionalUUID("estate_id"))
        case "moot_dataset_stats":
            let d = try decoder(arguments, ["dataset_id", "column", "estate_id"]); return .datasetStats(datasetID: try d.requireUUID("dataset_id"), column: try d.optionalString("column"), estateID: try d.optionalUUID("estate_id"))
        case "moot_vault_export":
            let d = try decoder(arguments, ["vaultPath", "scope", "estate_id"]); return .vaultExport(path: try text(d, "vaultPath"), scope: try d.optionalString("scope"), estateID: try d.optionalUUID("estate_id"))
        case "moot_vault_import":
            let d = try decoder(arguments, ["vaultPath", "mode", "estate_id"]); return .vaultImport(path: try text(d, "vaultPath"), mode: try d.optionalString("mode"), estateID: try d.optionalUUID("estate_id"))
        case "moot_vault_status":
            let d = try decoder(arguments, ["vaultPath"]); return .vaultStatus(path: try text(d, "vaultPath"))
        case "moot_vault_reconcile":
            let d = try decoder(arguments, ["vaultPath", "apply", "estate_id"]); return .vaultReconcile(path: try text(d, "vaultPath"), apply: try d.optionalBoolean("apply") ?? false, estateID: try d.optionalUUID("estate_id"))
        case "moot_vault_job":
            let d = try decoder(arguments, ["job_id"]); return .vaultJob(jobID: try d.requireUUID("job_id"))
        default: throw invalid("tool", "Unsupported data-mobility tool '\(tool)'.")
        }
    }
}
