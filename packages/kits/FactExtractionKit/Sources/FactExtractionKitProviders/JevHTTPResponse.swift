import Foundation
import FactExtractionKit

/// One HTTP response the transport read: its status and its body.
public struct JevHTTPResponse: Sendable, Equatable {
    public let status: Int
    public let body: Data
    public init(status: Int, body: Data) { self.status = status; self.body = body }
}
