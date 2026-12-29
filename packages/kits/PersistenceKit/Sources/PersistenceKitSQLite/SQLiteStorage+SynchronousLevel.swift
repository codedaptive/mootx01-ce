// SQLiteStorage+SynchronousLevel.swift
//
// Test seam: the write connection's live `PRAGMA synchronous` (0 OFF,
// 1 NORMAL, 2 FULL, 3 EXTRA), the twin of `walAutocheckpointPages()`. Reaches
// tests through `@testable import`; production never reads it.

extension SQLiteStorage {
    func synchronousLevel() async throws -> Int64 {
        try await backend.pragmaInt64("synchronous")
    }
}
