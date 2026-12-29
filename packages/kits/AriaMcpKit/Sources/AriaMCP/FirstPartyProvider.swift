// FirstPartyProvider.swift
import AriaMCPWire
import ServingLib

/// Fixed first-party catalog, installed by the daemon or entered in-process.
/// This is separate from the frozen Community namespace and dynamic product
/// handlers; an authenticated route may expose all three, while the ordinary
/// public lane exposes none.
public protocol FirstPartyProvider: Sendable {
    func isFirstPartyProviderTool(_ name: String) async -> Bool
    var firstPartyProviderToolList: [ProjectedTool] { get async }
    func dispatchFirstPartyProviderTool(
        name: String,
        arguments: JSONValue,
        context: FirstPartyProviderCallContext
    ) async throws -> JSONValue
}
