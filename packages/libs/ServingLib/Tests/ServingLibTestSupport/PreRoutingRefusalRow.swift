import Testing

public struct PreRoutingRefusalRow: Sendable, CustomTestStringConvertible {
    public let name: String
    public let method: String
    public let path: String
    public let headers: [String: String]
    public let status: Int?
    public let body: String?
    public var testDescription: String { name }

    public init(name: String, method: String, path: String, headers: [String: String], status: Int?, body: String?) {
        self.name = name
        self.method = method
        self.path = path
        self.headers = headers
        self.status = status
        self.body = body
    }
}
