// RowTap.swift
//
// The row-call counter behind `TapStorage`
// (SynapseKitIntegrationTestSupport+TapStorage.swift): a refused commit worker
// is checked to make no row call by reading `count` around the boundary. It
// copies the counting part of the unit `RowTap` in
// Tests/SynapseKitTests/SynapseKitTestSupport+RowTap.swift, without its hooks
// and faults: a test target cannot import another test target.

import Synchronization

/// Counts every row call that reaches storage.
final class RowTap: Sendable {
    private let calls = Mutex(0)

    var count: Int { calls.withLock { $0 } }

    func counted<R>(_ call: () async throws -> R) async rethrows -> R {
        calls.withLock { $0 += 1 }
        return try await call()
    }
}
