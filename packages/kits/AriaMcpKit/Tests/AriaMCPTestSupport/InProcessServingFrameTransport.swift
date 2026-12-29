import Foundation
import LoopbackHTTP
import ServingLib
@testable import AriaMCP

package struct InProcessServingFrameTransport: ServingFrameTransport {
    let dispatcher: ARIA_MCPDispatcher

    package init(dispatcher: ARIA_MCPDispatcher) {
        self.dispatcher = dispatcher
    }

    package func post(_ frame: Data, to endpoint: URL) async throws -> ServingHTTPReply {
        let host = [endpoint.host, endpoint.port.map(String.init)].compactMap { $0 }.joined(separator: ":")
        let request = HTTPRequest(
            method: "POST",
            path: endpoint.path,
            query: "",
            headers: ["host": host, "content-type": "application/json"],
            body: frame,
            contentLength: frame.count
        )
        let response = await HTTPServer.route(request, dispatcher: dispatcher)
        return ServingHTTPReply(status: response.status, body: response.body)
    }
}
