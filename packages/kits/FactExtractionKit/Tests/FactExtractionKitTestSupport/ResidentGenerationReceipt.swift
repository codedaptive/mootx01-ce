import Foundation
import ModelRuntimeKit

public enum ResidentGenerationReceipt {
    public static let schema = "resident-generation-v2"

    public static func run(record: ResidentBaseLoadRecord, adapterID: String, port: String,
                           peakBytes: Int64, peakMethod: String) throws -> [String: Any] {
        let assets = try record.assets.map { asset -> [String: Any] in
            guard !asset.files.isEmpty else { throw RuntimeFailure.assetMismatch }
            return ["step": asset.step.rawValue, "path": asset.path,
                    "files": asset.files.map { ["path": $0.path, "sha256": $0.sha256] }]
        }
        return ["schema": schema, "port": port, "run_id": record.runID.uuidString.lowercased(),
                "assets": assets, "adapter_id": adapterID, "peak_bytes": peakBytes, "peak_method": peakMethod]
    }

    public static func merged(previous: [String: Any]?, run: [String: Any]) -> [String: Any] {
        var runs: [[String: Any]] = []
        if let port = run["port"] as? String, let previous, previous["schema"] as? String == schema,
           previous["port"] as? String == port,
           let history = previous["runs"] as? [[String: Any]] {
            runs = Array(history.filter {
                $0["schema"] as? String == schema && $0["port"] as? String == port
                    && $0["run_id"] as? String != run["run_id"] as? String
            }.suffix(2))
        }
        runs.append(run)
        var result = run
        result["runs"] = runs
        var summary: [String: Any] = ["runs": runs.count, "complete": runs.count == 3,
                                      "run_ids": runs.compactMap { $0["run_id"] as? String }]
        summary["peak_method"] = run["peak_method"]
        summary["peak_bytes_max"] = runs.compactMap { ($0["peak_bytes"] as? NSNumber)?.intValue }.max()
        result["summary"] = summary
        return result
    }
}
