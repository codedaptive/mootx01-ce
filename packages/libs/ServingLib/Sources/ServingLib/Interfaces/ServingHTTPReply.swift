import Foundation

public struct ServingHTTPReply: Sendable, Equatable {
    public let status: Int?
    public let body: Data

    public init(status: Int?, body: Data) {
        self.status = status
        self.body = body
    }
}
