import Testing

public struct ServingRouteRow: Sendable, CustomTestStringConvertible {
    public let name: String
    public let method: String
    public let path: String
    public let headers: [String: String]
    public let body: String
    public let status: Int
    public let responseHeaders: [String: String]
    public let responseBody: String
    public let handled: Int
    public var testDescription: String { name }

    public init(
        name: String, method: String, path: String, headers: [String: String], body: String, status: Int,
        responseHeaders: [String: String], responseBody: String, handled: Int
    ) {
        self.name = name
        self.method = method
        self.path = path
        self.headers = headers
        self.body = body
        self.status = status
        self.responseHeaders = responseHeaders
        self.responseBody = responseBody
        self.handled = handled
    }
}
