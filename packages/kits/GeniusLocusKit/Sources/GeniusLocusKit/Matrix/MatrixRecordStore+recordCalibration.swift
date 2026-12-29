import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    /// Read/modify/write the twenty buckets in ONE transaction. Actor isolation
    /// alone is insufficient: actors can reenter while awaiting storage.
    public func recordCalibration(estateID: UUID, modelID: String, confidence: Float,
                                  outcome: MatrixCalibrationOutcome, now: Date) async throws -> MatrixCalibrationCurve {
        guard confidence.isFinite else { throw MatrixRecordError.corrupt("nonfinite confidence") }
        return try await storage.transaction(isolation: .serializable) { tx in
            let rows = try await tx.rowStore.query(table: "matrix_calibration", where: .and([
                Self.estatePredicate("matrix_calibration", estateID),
                .eq(Column(table: "matrix_calibration", name: "model_id"), .text(modelID))
            ]), orderBy: [], limit: 21, offset: nil)
            var buckets = Array(repeating: MatrixCalibrationBucket(), count: 20)
            var timestamp: Double?
            if !rows.isEmpty {
                guard rows.count == 20 else { throw MatrixRecordError.corrupt("incomplete calibration curve") }
                var seen: Set<Int> = []
                let storedTimestamp = rows[0]["updated_seconds"] ?? .null
                for row in rows {
                    guard case let .int(index)? = row["bucket"], (0..<20).contains(index),
                          case let .int(count)? = row["count"], (0...Int64(Int32.max - 1)).contains(count),
                          case let .float(rate)? = row["success_rate"], rate.isFinite, (0...1).contains(rate),
                          seen.insert(Int(index)).inserted,
                          (row["updated_seconds"] ?? .null) == storedTimestamp else { throw MatrixRecordError.corrupt("invalid calibration record") }
                    buckets[Int(index)] = MatrixCalibrationBucket(count: Int32(count), successRate: Float(rate))
                    if case let .float(value)? = row["updated_seconds"] {
                        guard value.isFinite, timestamp == nil || timestamp == value else { throw MatrixRecordError.corrupt("inconsistent calibration timestamp") }
                        timestamp = value
                    }
                }
            }
            var registry = MatrixCalibrationRegistry(curves: [modelID: MatrixCalibrationCurve(buckets: buckets)],
                updateTimestamps: timestamp.map { [modelID: $0 - Date.timeIntervalBetween1970AndReferenceDate] } ?? [:])
            registry.recordWithDecay(modelID: modelID, claimedConfidence: confidence, outcome: outcome, now: now)
            let curve = registry.curves[modelID]!
            try await Self.writeCurve(tx.rowStore, estateID: estateID, modelID: modelID, curve: curve,
                                      timestamp: now.timeIntervalSince1970)
            return curve
        }
    }
}
