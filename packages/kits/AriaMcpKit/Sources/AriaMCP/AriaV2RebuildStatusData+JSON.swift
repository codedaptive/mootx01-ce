import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2RebuildStatusData {
    var json: JSONValue {
        var values: [String: JSONValue] = ["state": .string(state)]
        if let lastMaintenance { values["last_maintenance"] = lastMaintenance }
        if let matrix {
            let h = matrix.watermark
            values["matrix"] = .object([
                "phase": .string(matrix.phase.rawValue),
                "generation": matrix.generation.map(JSONValue.string) ?? .null,
                "watermark": .string("\(h.physicalTime).\(h.logicalCount).\(h.nodeID)"),
                "reason": matrix.reason.map(JSONValue.string) ?? .null,
                "migration_phase": .string(matrix.migrationPhase),
                "reclaimed_bytes": .integer(matrix.reclaimedBytes)
            ])
        }
        if let progress {
            values["progress"] = .object([
                "phase": .string(progress.phase.rawValue),
                "model_id": .string(progress.modelID),
                "done": .integer(Int64(progress.done)),
                "total": .integer(Int64(progress.total))
            ])
        }
        return .object(values)
    }
}
