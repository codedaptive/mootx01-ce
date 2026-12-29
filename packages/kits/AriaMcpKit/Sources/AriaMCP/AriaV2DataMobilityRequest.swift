import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

/// Data-mobility operations are dispatched only once their selected surface
/// supplies one lower-kit authority. This enum is the only value that crosses
/// that boundary; neither legacy dispatch text nor legacy JSON does.
public enum AriaV2DataMobilityRequest: Sendable {
    /// `scope`, `lanes` and the imports' `topics` are nil when the call omitted
    /// them; the authority applies the defaults (`estate`, `all`, `cycle`), so a
    /// reply can tell a sent value from a defaulted one.
    case reindex(estateID: UUID?, scope: String? = nil, wingID: UUID? = nil, lanes: String? = nil)
    /// `mode` is nil when the call omitted it: the authority runs `suspectOnly`.
    case reclassifyFDC(estateID: UUID?, apply: Bool, mode: String?, limit: Int?)
    case reclassifyFDCScorer(estateID: UUID?, apply: Bool, limit: Int?, selections: [LatticeApplyRequest])
    case palaceImport(path: String, mode: ImportMode, estateID: UUID?, topics: String? = nil)
    case jsonImport(path: String, estateID: UUID?, returnIDMap: Bool, topics: String? = nil)
    case fileDataset(name: String, location: String, columns: [JSONValue]?, rows: [JSONValue]?, csvPath: String?, wing: String?, sensitivity: String?, estateID: UUID?)
    case datasetQuery(datasetID: UUID, whereClause: JSONValue?, orderBy: [JSONValue]?, limit: Int?, columns: [JSONValue]?, estateID: UUID?)
    case datasetStats(datasetID: UUID, column: String?, estateID: UUID?)
    case vaultExport(path: String, scope: String?, estateID: UUID?)
    case vaultImport(path: String, mode: String?, estateID: UUID?)
    case vaultStatus(path: String)
    case vaultReconcile(path: String, apply: Bool, estateID: UUID?)
    case vaultJob(jobID: UUID)

    public enum ImportMode: String, Sendable, CaseIterable { case foreground, background }

    public var tool: String {
        switch self {
        case .reindex: return "moot_reindex"
        case .reclassifyFDC, .reclassifyFDCScorer: return "moot_reclassify_fdc"
        case .palaceImport: return "moot_palace_import"
        case .jsonImport: return "moot_json_import"
        case .fileDataset: return "moot_file_dataset"
        case .datasetQuery: return "moot_dataset_query"
        case .datasetStats: return "moot_dataset_stats"
        case .vaultExport: return "moot_vault_export"
        case .vaultImport: return "moot_vault_import"
        case .vaultStatus: return "moot_vault_status"
        case .vaultReconcile: return "moot_vault_reconcile"
        case .vaultJob: return "moot_vault_job"
        }
    }

    public var effect: AriaV2OperationEffect {
        switch self {
        // vaultExport writes a vault at the caller's path: a write, as the
        // mutation inventory lists it.
        case .datasetQuery, .datasetStats, .vaultStatus, .vaultJob: return .read
        default: return .write
        }
    }
}
