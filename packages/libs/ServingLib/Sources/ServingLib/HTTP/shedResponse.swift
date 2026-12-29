import Foundation
import LoopbackHTTP

public func shedResponse() -> HTTPResponse {
    HTTPResponse(
        status: 503,
        headers: ["Content-Type": "application/json", "Retry-After": "1"],
        body: Data(#"{"error":"service_unavailable","retry_after":1}"#.utf8)
    )
}
