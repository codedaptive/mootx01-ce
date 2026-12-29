import Foundation
import LoopbackHTTP

func errorResponse(_ status: Int, _ error: String) -> HTTPResponse {
    HTTPResponse(
        status: status,
        headers: ["Content-Type": "application/json"],
        body: Data(#"{"error":"\#(error)"}"#.utf8)
    )
}
