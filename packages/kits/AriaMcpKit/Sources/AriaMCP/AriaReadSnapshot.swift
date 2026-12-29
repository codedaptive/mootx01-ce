// No sibling test file (S-537): data only; HTTPServerManagerLaneSnapshotTests checks the bytes the builders put in it.

import Foundation

/// One read-only JSON snapshot: the status and body bytes a side-channel read
/// serves. The content type is always `application/json`. The builders that make
/// it (`latticeSnapshot`, `adminEstatesSnapshot`) take no transport, request or
/// authentication, so any host can serve the same bytes the loopback routes do.
public struct AriaReadSnapshot: Sendable, Equatable {
    /// The HTTP status the route answers with.
    public let status: Int
    /// The exact JSON body bytes.
    public let body: Data

    public init(status: Int, body: Data) {
        self.status = status
        self.body = body
    }
}
