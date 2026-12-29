import ServingLib

package actor RecordingHandler: JSONRPCHandler {
    package private(set) var received: [JSONRPCRequest] = []

    package init() {}

    package func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? {
        received.append(request)
        guard let id = request.id else { return nil }
        return .ok(id, .object(["method": .string(request.method)]))
    }
}
