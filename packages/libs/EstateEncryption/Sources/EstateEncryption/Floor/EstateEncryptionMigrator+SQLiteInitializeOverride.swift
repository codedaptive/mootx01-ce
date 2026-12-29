import Synchronization

extension EstateEncryptionMigrator {
    /// Test seam for the recorded `sqlite3_initialize()` result. The initialiser runs at most once,
    /// on the first read of `result`, and its value is cached. `initialiserRuns` reports how many
    /// times it has run. The initialiser runs under a lock, so it must not call `sqliteOpenV2` with
    /// the same seam. Nothing outside the tests builds one.
    final class SQLiteInitializeOverride: Sendable {
        private struct State: Sendable {
            var result: Int32?
            var runs = 0
        }

        private let initialiser: @Sendable () -> Int32
        private let state = Mutex(State())

        /// A seam whose recorded result is what `initialiser` returns, taken once.
        init(_ initialiser: @escaping @Sendable () -> Int32) {
            self.initialiser = initialiser
        }

        /// The recorded result. The first read runs the initialiser; later reads return its cached value.
        var result: Int32 {
            state.withLock { box in
                if let cached = box.result { return cached }
                let value = initialiser()
                box.result = value
                box.runs += 1
                return value
            }
        }

        /// How many times the initialiser has run: 0 before the first read of `result`, 1 after.
        var initialiserRuns: Int {
            state.withLock { $0.runs }
        }
    }

    /// The seam for the recorded SQLite initialisation result. When set, `sqliteOpenV2` takes its
    /// refusal decision from this cached result, in place of `sqliteInitializeResult`. The recorded
    /// result is still read first (see `sqliteOpenV2`). The override is scoped to `withValue` and
    /// restored on every exit; nothing outside the tests sets it.
    @TaskLocal static var sqliteInitializeOverride: SQLiteInitializeOverride? = nil
}
