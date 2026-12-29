import Foundation

public protocol StdinFrameSource: Sendable {
    func nextChunk() async -> Data
}
