import Foundation
import GeniusLocusKit
import ServingLib

public func holdingForegroundGate<T>(
    _ gate: ForegroundGate?,
    method: String,
    params: JSONValue?,
    now: () -> Date,
    _ body: () async throws -> T
) async rethrows -> T {
    guard let gate, foregroundTicketDue(method: method, params: params) else { return try await body() }
    gate.enter()
    defer { gate.leave(now: now()) }
    return try await body()
}
