import Foundation
import LoopbackHTTP

extension HTTPServer {
    static func isEventStreamRequest(_ request: HTTPRequest) -> Bool {
        request.method == "GET" && request.path == "/api/events" && request.wantsEventStream
    }
}
