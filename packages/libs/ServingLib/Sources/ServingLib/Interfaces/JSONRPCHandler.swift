public protocol JSONRPCHandler: Sendable {
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse?
}
