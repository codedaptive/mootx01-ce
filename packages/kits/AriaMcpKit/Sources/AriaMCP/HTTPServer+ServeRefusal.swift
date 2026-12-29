import LoopbackHTTP

extension HTTPServer {
    static func serveRefusal(
        _ fd: Int32,
        request: HTTPRequest,
        dispatcher: ARIA_MCPDispatcher
    ) async {
        let refusal = await route(request, dispatcher: dispatcher.publicLane)
        if !Self.isEventStreamRequest(request) {
            Self.recordResponseCounters(status: refusal.status)
        }
        refusal.send(fd: fd)
        if refusal.status == 421, request.isBodyTruncated {
            await Self.drainUnreadBody(fd: fd)
        }
    }
}
