import Foundation
import ModelRuntimeKit

public enum ResidentBaseLoadReceipt {
    public static let schema = "resident-base-load-v3"

    public static func record(port: String, loadRecord: ResidentBaseLoadRecord, adapterInputs: Int,
                              checkpointSHA256: String, peakBytes: Int64, peakMethod: PeakMemoryMethod) throws(RuntimeFailure) -> [String: Any] {
        let assets = try loadRecord.assets.map { (entry: ResidentBaseAsset) throws(RuntimeFailure) -> [String: Any] in
            guard !entry.files.isEmpty else { throw .assetMismatch }
            var row: [String: Any] = ["step": entry.step.rawValue, "path": entry.path]
            row["files"] = entry.files.map { ["path": $0.path, "sha256": $0.sha256] }
            row["function"] = entry.function
            return row
        }
        return [
            "schema": schema, "port": port,
            "kv_max": loadRecord.kvMax, "prefill_input_length": loadRecord.prefillInputLength,
            "bound_adapter_input_count": loadRecord.boundAdapterInputCount,
            "adapter_inputs": adapterInputs, "bound_adapter": loadRecord.boundAdapter,
            "advertised_maximum_input": loadRecord.advertisedMaximumInput,
            "checkpoint_sha256": checkpointSHA256, "declared_precision": "fp16",
            "assets": assets, "run_id": loadRecord.runID.uuidString.lowercased(),
            "peak_bytes": peakBytes, "peak_method": peakMethod.rawValue,
        ]
    }
}
