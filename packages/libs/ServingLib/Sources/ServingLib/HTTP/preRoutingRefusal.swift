import LoopbackHTTP

public func preRoutingRefusal(_ request: HTTPRequest, profile: ServingProfile) -> HTTPResponse? {
    guard isLoopbackHost(request.headers["host"]) else {
        return errorResponse(421, "misdirected_request")
    }
    guard isOriginAllowed(request.origin) else {
        return errorResponse(403, "forbidden_origin")
    }
    guard !isFirstPartyTarget(request.path, profile: profile) else {
        return errorResponse(404, "not_found")
    }
    return nil
}
