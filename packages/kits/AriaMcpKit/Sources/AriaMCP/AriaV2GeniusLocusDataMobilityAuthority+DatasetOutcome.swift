import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit
import ServingLib

/// The dataset file, query and stats lowers.
extension AriaV2GeniusLocusDataMobilityAuthority {
    func datasetOutcome(_ request: AriaV2DataMobilityRequest) async throws -> AriaV2DataMobilityOutcome {
        switch request {
        case .fileDataset(let name, let location, let columns, let rows, let csvPath, let wing, let sensitivity, _):
            var arguments: [String: JSONValue] = ["name": .string(name), "location": .string(location)]
            if let columns { arguments["columns"] = .array(columns) }
            if let rows { arguments["rows"] = .array(rows) }
            if let csvPath { arguments["csv_path"] = .string(csvPath) }
            if let wing { arguments["wing"] = .string(wing) }
            if let sensitivity { arguments["sensitivity"] = .string(sensitivity) }
            return .init(data: try await DatasetTools.directFileDataset(
                arguments: arguments, kit: kit, handle: handle, now: now))

        case .datasetQuery(let datasetID, let whereClause, let orderBy, let limit, let columns, _):
            var arguments: [String: JSONValue] = ["id": .string(AriaV2ArgumentDecoder.canonicalUUID(datasetID))]
            if let whereClause { arguments["where"] = whereClause }
            if let orderBy { arguments["order_by"] = .array(orderBy) }
            if let limit { arguments["limit"] = .integer(Int64(limit)) }
            if let columns { arguments["columns"] = .array(columns) }
            do {
                return .init(
                    data: try await DatasetTools.directDatasetQuery(arguments: arguments, kit: kit, handle: handle),
                    compactText: "Dataset query complete.")
            } catch is DatasetTools.DirectFailure {
                throw AriaV2DataMobilityLower.Failure.refusal(.init(
                    code: "dataset_unavailable",
                    message: "The requested dataset is not available to this caller.",
                    retryable: false))
            }

        case .datasetStats(let datasetID, let column, _):
            var arguments: [String: JSONValue] = ["id": .string(AriaV2ArgumentDecoder.canonicalUUID(datasetID))]
            if let column { arguments["column"] = .string(column) }
            do {
                return .init(
                    data: try await DatasetTools.directDatasetStats(arguments: arguments, kit: kit, handle: handle),
                    compactText: "Dataset statistics are available.")
            } catch is DatasetTools.DirectFailure {
                throw AriaV2DataMobilityLower.Failure.refusal(.init(
                    code: "dataset_unavailable",
                    message: "The requested dataset is not available to this caller.",
                    retryable: false))
            }

        default:
            throw AriaV2DataMobilityLower.unavailable(request.tool)
        }
    }
}
