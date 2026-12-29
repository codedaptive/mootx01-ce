import AriaMCPWire
import ServingLib

extension AriaV2DataMobilityRequest {
    /// The caller's arguments a write's confirmation builder reads, rebuilt
    /// from the decoded request when the raw object is gone (the selected
    /// dispatcher hands over only the request). The builders read only whether
    /// a defaulted argument was sent, and the request keeps each of those
    /// optional (nil when omitted), so omission is exact: reindex `scope` and
    /// `lanes`, import `topics`, reclassify `mode`, file-dataset `sensitivity`
    /// and vault-export `scope`. `return_id_map` is present when it is true, the
    /// only value that adds the id map, and a scorer's `apply` when it is true,
    /// the only value that drops the selection echoes from its changes. A
    /// data-mobility read rebuilds nothing.
    var confirmationArguments: JSONValue {
        var arguments: [String: JSONValue] = [:]
        switch self {
        case .reindex(_, let scope, _, let lanes):
            arguments["scope"] = scope.map(JSONValue.string)
            arguments["lanes"] = lanes.map(JSONValue.string)
        case .reclassifyFDC(_, _, let mode, _):
            arguments["mode"] = mode.map(JSONValue.string)
        case .reclassifyFDCScorer(_, let apply, _, _):
            arguments["mode"] = .string("scorer")
            arguments["apply"] = apply ? .bool(true) : nil
        case .palaceImport(_, _, _, let topics):
            arguments["topics"] = topics.map(JSONValue.string)
        case .jsonImport(_, _, let returnIDMap, let topics):
            arguments["return_id_map"] = returnIDMap ? .bool(true) : nil
            arguments["topics"] = topics.map(JSONValue.string)
        case .fileDataset(_, _, _, _, _, _, let sensitivity, _):
            arguments["sensitivity"] = sensitivity.map(JSONValue.string)
        case .vaultExport(_, let scope, _):
            arguments["scope"] = scope.map(JSONValue.string)
        default:
            break
        }
        return .object(arguments)
    }
}
