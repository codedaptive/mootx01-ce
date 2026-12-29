import Foundation

struct CoreAIEntrypointAsset: Sendable {
    let url: URL
    let functionPrefix: String
    let inputNames: [String]
    let outputName: String
}
