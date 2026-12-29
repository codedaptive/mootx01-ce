import Foundation
import LoopbackHTTP

public func routeServingRequest(
    _ request: HTTPRequest,
    profile: ServingProfile,
    handler: any JSONRPCHandler,
    hostRoutes: any ServingHostRoutes,
    logger: any ServingLogger
) async -> HTTPResponse {
    if let refusal = preRoutingRefusal(request, profile: profile) {
        return refusal
    }
    if request.method == "GET" {
        return await hostRoutes.get(request) ?? errorResponse(404, "not_found")
    }
    guard request.method == "POST" else {
        return HTTPResponse(
            status: 405,
            headers: ["Content-Type": "application/json", "Allow": "POST"],
            body: Data(#"{"error":"method_not_allowed"}"#.utf8)
        )
    }
    if let hostResponse = await hostRoutes.post(request) {
        return hostResponse
    }
    guard let response = await dispatchJSONRPC(request.body, handler: handler) else {
        return HTTPResponse(status: 202)
    }
    return jsonRPCHTTPResponse(response, logger: logger)
}
