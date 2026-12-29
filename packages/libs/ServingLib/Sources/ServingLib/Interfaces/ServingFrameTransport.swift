import Foundation

public protocol ServingFrameTransport: Sendable {
    func post(_ frame: Data, to endpoint: URL) async throws -> ServingHTTPReply
}
