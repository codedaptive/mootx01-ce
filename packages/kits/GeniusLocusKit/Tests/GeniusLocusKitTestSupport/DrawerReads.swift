import Foundation

/// Reads of the `drawers` table while measuring: calls and rows returned.
public final class DrawerReads: @unchecked Sendable {
    private let lock = NSLock()
    private var on = false
    private var counted = (calls: 0, rows: 0)
    func record(_ table: String, rows: Int) {
        guard table == "drawers" else { return }
        lock.withLock { if on { counted.calls += 1; counted.rows += rows } }
    }
    public func measure<T>(_ work: () async throws -> T) async throws -> (T, (calls: Int, rows: Int)) {
        lock.withLock { counted = (0, 0); on = true }
        defer { lock.withLock { on = false } }
        let value = try await work()
        return (value, lock.withLock { counted })
    }
}
