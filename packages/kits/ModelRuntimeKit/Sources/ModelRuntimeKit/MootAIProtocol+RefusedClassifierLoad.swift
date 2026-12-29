extension MootAIProtocol {
    public struct RefusedClassifierLoad: Sendable, Equatable {
        public let protocolVersion: UInt32
        public let requestID: UInt64
        public let packageID: String
        let operationCount: Int
    }
}
