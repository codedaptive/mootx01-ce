import LoopbackHTTP

public protocol ServingHostRoutes: Sendable {
    func get(_ request: HTTPRequest) async -> HTTPResponse?
    func post(_ request: HTTPRequest) async -> HTTPResponse?
}
