import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport

extension ResidentRunReceipts {
    public static func write(record: ResidentBaseLoadRecord, manifest: LoRABaseManifest, adapterID: String, port: String,
                             peakBytes: Int64, peakMethod: PeakMemoryMethod, environment: [String: String],
                             temporaryDirectory: URL, outside package: URL) throws -> ResidentRunReceipts {
        let destination = ValidationReceipt.destination(environment: environment, temporaryDirectory: temporaryDirectory,
            defaultName: "moot-resident-generation-\(port).json")
        var previous: [String: Any]?
        if FileManager.default.fileExists(atPath: destination.path) {
            guard let receipt = try JSONSerialization.jsonObject(with: Data(contentsOf: destination)) as? [String: Any] else {
                throw CocoaError(.fileReadCorruptFile)
            }
            previous = receipt
        }
        let receipts = try build(record: record, manifest: manifest, adapterID: adapterID, port: port,
            peakBytes: peakBytes, peakMethod: peakMethod, destination: destination, previous: previous)
        _ = try ValidationReceipt.write(receipts.generation, to: receipts.generationURL, outside: package)
        _ = try ValidationReceipt.write(receipts.load, to: receipts.loadURL, outside: package)
        return receipts
    }
}
