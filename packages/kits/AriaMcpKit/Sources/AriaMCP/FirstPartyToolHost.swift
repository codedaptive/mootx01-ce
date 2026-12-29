// FirstPartyToolHost.swift

/// A first-party handler that owns resident-process lifecycle.
public protocol FirstPartyToolHost: FirstPartyToolHandler {
    func start() async throws
    func stop() async
}
