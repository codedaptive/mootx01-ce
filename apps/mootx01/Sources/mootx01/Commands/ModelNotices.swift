import Foundation

enum ModelNotices: PayloadFile {
    static let fileName = "THIRD_PARTY_MODEL_NOTICES.txt"
    static let missingDetail = " (the model release assets do not)"
    static let stagingTag = "notices"

    static func place(modelsDirectory: URL, payloadDirectories: [URL]) -> PayloadFileOutcome<ModelNotices> {
        place(into: modelsDirectory, from: payloadDirectories)
    }
}
