public protocol MCPToolListSource: Sendable {
    func toolDescriptors() async -> [MCPToolDescriptor]
}
