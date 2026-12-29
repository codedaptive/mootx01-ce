/// Builds and starts a live transport for one backend, performs its initialize
/// handshake, and returns the ready `BridgeBackend` handle. A backend whose handshake
/// fails is stopped before the error is thrown, so no half-started process is left behind.
func startBackend(_ config: BackendConfig) async throws -> BridgeBackend {
    let transport = RawMCPBackend(name: config.name, command: config.command)
    try await transport.start()
    // The handshake runs before any client request, so the first real tools/call lands on
    // an initialized server.
    let initMessage = try backendInitializeMessage()
    let detail: String?
    do {
        let reply = try await transport.sendAndReceive(initMessage)
        detail = initializeFailure(reply)
    } catch {
        detail = "\(error)"
    }
    if let detail {
        await transport.stop()
        throw MCPError(description: "backend \(config.name) initialize failed: \(detail)")
    }
    return BridgeBackend(transport: transport, name: config.name, verbMap: config.verbMap)
}
