// FaultCell.swift

import Foundation
import PersistenceKit

// MARK: - FaultCell

/// Thread-safe shared state controlling a single table-level query fault.
///
/// `FaultCell` is intentionally a class so it can be shared by reference
/// between a `FaultingStorage` and the test that arms/disarms it.
/// `@unchecked Sendable` is correct: all mutable state is protected by the
/// embedded `NSLock`.
public final class FaultCell: @unchecked Sendable {

    private let lock = NSLock()
    private let target: String
    private var armed: StorageError?

    /// Create a disarmed cell targeting `table`.
    ///
    /// - Parameter table: The table whose `query` calls will throw when
    ///   the cell is armed. Non-matching tables always forward normally.
    public init(table: String) {
        self.target = table
    }

    /// Arm the cell: the next (and all subsequent) `query` calls for the
    /// target table will throw `error` instead of querying the backend.
    public func arm(_ error: StorageError) {
        lock.lock()
        defer { lock.unlock() }
        armed = error
    }

    /// Disarm the cell: subsequent `query` calls forward normally.
    public func disarm() {
        lock.lock()
        defer { lock.unlock() }
        armed = nil
    }

    /// If the cell is armed and `table` matches the target, returns the
    /// stored error. Otherwise returns `nil` (forward normally).
    public func tryFire(table: String) -> StorageError? {
        lock.lock()
        defer { lock.unlock() }
        guard table == target else { return nil }
        return armed
    }
}
