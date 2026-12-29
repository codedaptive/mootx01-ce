import Foundation
import LoopbackHTTP

public func capacityResponse() -> HTTPResponse {
    HTTPResponse(
        status: 503,
        headers: ["Content-Type": "application/json", "Retry-After": "5"],
        body: Data(#"{"error":"sse_capacity_exceeded"}"#.utf8)
    )
}
