import Foundation

enum ShippedModelsManifest: PayloadFile {
    static let fileName = "models.json"
    static let missingDetail = ""
    static let stagingTag = "models-json"

    static func place(modelsDirectory: URL, payloadDirectories: [URL]) -> PayloadFileOutcome<ShippedModelsManifest> {
        place(into: modelsDirectory.standardizedFileURL.deletingLastPathComponent(),
              from: payloadDirectories.map { $0.standardizedFileURL.deletingLastPathComponent() })
    }
}
