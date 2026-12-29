import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    public func loadCalibration(estateID: UUID) async throws -> MatrixCalibrationRegistry {
        var curves: [String: MatrixCalibrationCurve] = [:], times: [String: Double] = [:]
        var pending: [String: [MatrixCalibrationBucket]] = [:], seen: [String: Set<Int>] = [:]
        var timestamps: [String: TypedValue] = [:]
        var offset = 0
        while true {
            let rows = try await storage.rowStore.query(table: "matrix_calibration", where: Self.estatePredicate("matrix_calibration", estateID),
                orderBy: [OrderClause(column: Column(table: "matrix_calibration", name: "model_id"), direction: .ascending),
                          OrderClause(column: Column(table: "matrix_calibration", name: "bucket"), direction: .ascending)],
                limit: Self.batchSize, offset: offset)
            for row in rows {
                let model = Self.text(row.values, "model_id"), index = Int(Self.int(row.values, "bucket"))
                let count = Self.int(row.values, "count")
                guard (0..<20).contains(index), count >= 0, count <= Int32.max,
                    case let .float(rate)? = row["success_rate"], rate.isFinite, (0...1).contains(rate),
                    seen[model, default: []].insert(index).inserted else {
                    throw MatrixRecordError.corrupt("invalid calibration bucket")
                }
                if pending[model] == nil { pending[model] = Array(repeating: MatrixCalibrationBucket(), count: 20) }
                pending[model]?[index] = MatrixCalibrationBucket(count: Int32(count), successRate: Float(rate))
                let storedTimestamp = row["updated_seconds"] ?? .null
                guard timestamps[model] == nil || timestamps[model] == storedTimestamp else {
                    throw MatrixRecordError.corrupt("inconsistent calibration timestamp")
                }
                timestamps[model] = storedTimestamp
                switch storedTimestamp {
                case .float(let timestamp) where timestamp.isFinite:
                    times[model] = timestamp - Date.timeIntervalBetween1970AndReferenceDate
                case .null: break
                default: throw MatrixRecordError.corrupt("invalid calibration timestamp")
                }
            }
            offset += rows.count
            if rows.count < Self.batchSize { break }
        }
        for (model, buckets) in pending {
            guard seen[model]?.count == 20 else { throw MatrixRecordError.corrupt("incomplete calibration curve") }
            curves[model] = MatrixCalibrationCurve(buckets: buckets)
        }
        return MatrixCalibrationRegistry(curves: curves, updateTimestamps: times)
    }
}
