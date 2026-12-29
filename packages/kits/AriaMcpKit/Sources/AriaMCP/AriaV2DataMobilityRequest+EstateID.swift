import Foundation

/// The estate the request names (`estate_id`): nil when the call omitted it
/// or the tool takes none (vault status, vault job).
extension AriaV2DataMobilityRequest {
    var estateID: UUID? {
        switch self {
        case .reindex(let estateID, _, _, _): return estateID
        case .reclassifyFDC(let estateID, _, _, _), .reclassifyFDCScorer(let estateID, _, _, _): return estateID
        case .palaceImport(_, _, let estateID, _), .jsonImport(_, let estateID, _, _): return estateID
        case .fileDataset(_, _, _, _, _, _, _, let estateID): return estateID
        case .datasetQuery(_, _, _, _, _, let estateID), .datasetStats(_, _, let estateID): return estateID
        case .vaultExport(_, _, let estateID), .vaultImport(_, _, let estateID): return estateID
        case .vaultReconcile(_, _, let estateID): return estateID
        case .vaultStatus(_), .vaultJob(_): return nil
        }
    }
}
