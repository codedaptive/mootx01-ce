import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport

public struct ResidentRunReceipts {
    public let generation: [String: Any]
    public let generationURL: URL
    public let load: [String: Any]
    public let loadURL: URL

    public static func build(record: ResidentBaseLoadRecord, manifest: LoRABaseManifest, adapterID: String, port: String,
                             peakBytes: Int64, peakMethod: PeakMemoryMethod, destination: URL,
                             previous: [String: Any]?) throws -> ResidentRunReceipts {
        let run = try ResidentGenerationReceipt.run(record: record, adapterID: adapterID, port: port,
            peakBytes: peakBytes, peakMethod: peakMethod.rawValue)
        return ResidentRunReceipts(
            generation: ResidentGenerationReceipt.merged(previous: previous, run: run), generationURL: destination,
            load: try ResidentBaseLoadReceipt.record(port: port, loadRecord: record, adapterInputs: manifest.adapterInputs.count,
                checkpointSHA256: manifest.checkpointSHA256, peakBytes: peakBytes, peakMethod: peakMethod),
            loadURL: destination.deletingLastPathComponent().appendingPathComponent(
                "moot-resident-base-load-\(port)-\(record.runID.uuidString.lowercased()).json", isDirectory: false))
    }
}
