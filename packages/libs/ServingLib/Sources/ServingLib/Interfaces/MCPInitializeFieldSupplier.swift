public protocol MCPInitializeFieldSupplier: Sendable {
    func serverInfoFields() -> [String: JSONValue]
    func capabilityFields() -> [String: JSONValue]
}
