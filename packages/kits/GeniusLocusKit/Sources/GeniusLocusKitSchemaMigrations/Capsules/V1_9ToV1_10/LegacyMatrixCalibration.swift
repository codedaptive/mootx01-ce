#if GLK_MIGRATION_V1_9_TO_V1_10
import Foundation
import GeniusLocusKit
import PersistenceKit

/// Read only the non-rebuildable portion. Neither a legacy matrix object nor a
/// legacy writer is retained in the current runtime.
enum LegacyMatrixCalibration {
    private struct Envelope: Decodable {
        let schemaVersion: Int
        let calibration: MatrixCalibrationRegistry
    }
    static func decode(_ bytes: Data) throws -> MatrixCalibrationRegistry {
        let envelope = try JSONDecoder().decode(Envelope.self, from: bytes)
        guard envelope.schemaVersion == 1 else { throw MatrixRecordError.corrupt("unsupported legacy matrix version") }
        for (model, curve) in envelope.calibration.curves {
            guard curve.buckets.count == 20,
                  curve.buckets.allSatisfy({ $0.count >= 0 && $0.successRate.isFinite && (0...1).contains($0.successRate) }),
                  envelope.calibration.updateTimestamps[model]?.isFinite != false else {
                throw MatrixRecordError.corrupt("unreadable legacy calibration; refusing retirement")
            }
        }
        guard Set(envelope.calibration.updateTimestamps.keys).isSubset(of: Set(envelope.calibration.curves.keys)) else {
            throw MatrixRecordError.corrupt("orphan legacy calibration timestamp")
        }
        return envelope.calibration
    }
}
#endif
