import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    public func saveCalibration(estateID: UUID, registry: MatrixCalibrationRegistry, modelID: String) async throws {
        guard let curve = registry.curves[modelID] else { return }
        let timestamp = registry.updateTimestamps[modelID].map { $0 + Date.timeIntervalBetween1970AndReferenceDate }
        try await storage.transaction(isolation: .serializable) { tx in
            try await Self.writeCurve(tx.rowStore, estateID: estateID, modelID: modelID, curve: curve, timestamp: timestamp)
        }
    }

    static func writeCurve(_ rows: any RowStore, estateID: UUID, modelID: String,
                                   curve: MatrixCalibrationCurve, timestamp: Double?) async throws {
        guard curve.buckets.count == 20, timestamp?.isFinite != false else {
            throw MatrixRecordError.corrupt("invalid calibration curve or timestamp")
        }
        for (index, bucket) in curve.buckets.enumerated() {
            guard bucket.count >= 0, bucket.successRate.isFinite, (0...1).contains(bucket.successRate) else {
                throw MatrixRecordError.corrupt("invalid calibration bucket")
            }
            try await rows.upsert(table: "matrix_calibration", values: [
                    "estate_id": .text(Self.estateKey(estateID)), "model_id": .text(modelID),
                    "bucket": .int(Int64(index)), "count": .int(Int64(bucket.count)),
                    "success_rate": .float(Double(bucket.successRate)),
                    "updated_seconds": timestamp.map(TypedValue.float) ?? .null
                ], conflictColumns: ["estate_id", "model_id", "bucket"])
        }
    }
}
