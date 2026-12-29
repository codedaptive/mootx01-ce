// FirstPartyToolHandler.swift
import AriaMCPWire
import ServingLib

/// Dynamic tools contributed by a product attached to the resident daemon.
/// The dispatcher consults this surface only on a successfully authenticated
/// first-party request; the ordinary HTTP lane strips it before dispatch.
public protocol FirstPartyToolHandler: Sendable {
    func isFirstPartyTool(_ name: String) async -> Bool
    var firstPartyToolList: [ProjectedTool] { get async }
    func dispatch(name: String, arguments: JSONValue) async throws -> JSONValue
}
