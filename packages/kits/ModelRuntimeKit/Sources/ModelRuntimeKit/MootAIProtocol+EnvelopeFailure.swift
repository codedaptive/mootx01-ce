extension MootAIProtocol {
    static func envelopeFailure(requestID: UInt64, protocolVersion: UInt32, operationCount: Int,
                                serving name: String) -> Response? {
        guard protocolVersion == version else {
            return Response.failure(requestID: requestID, error: "unsupported \(name) protocol \(protocolVersion)")
        }
        guard operationCount == 1 else {
            return Response.failure(requestID: requestID, error: "\(name) request must select exactly one operation")
        }
        return nil
    }
}
