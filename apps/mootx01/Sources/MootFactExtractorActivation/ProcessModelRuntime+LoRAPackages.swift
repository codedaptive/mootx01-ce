#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension ProcessModelRuntime {
    static func validateBasePackage(directory: URL) throws -> String {
        do { return try LoRABaseManifest.read(directory: directory).checkpointSHA256 }
        catch { throw FactExtractionError.invalidRequest("the base package is refused: \(error)") }
    }

    static func validateAdapterPackage(directory: URL) throws -> String {
        func read(_ name: String) throws -> Data {
            do { return try Data(contentsOf: directory.appendingPathComponent(name)) }
            catch {
                throw FactExtractionError.invalidRequest(
                    "the adapter package is refused: \(name) is unreadable: \(error.localizedDescription)")
            }
        }
        do {
            let manifest = try LoRAAdapterManifest(data: read(LoRAAdapterManifest.fileName),
                                                   package: directory.lastPathComponent)
            let bytes = try read(LoRATensorFile.fileName)
            let file = try LoRATensorFile(data: bytes, adapter: manifest.adapterID)
            try LoRACheck.checkTensorFile(file, against: manifest)
            return sha256Hex(bytes)
        } catch let refusal as LoRARefusal {
            throw FactExtractionError.invalidRequest("the adapter package is refused: \(refusal)")
        }
    }
}
#endif
