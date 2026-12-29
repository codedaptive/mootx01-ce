import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing

// MARK: - Scratch directories
//
// Every file a SynapseKit test writes lives inside a scratch directory, never
// loose in the temp dir. The code under test derives sibling files from the
// path it is handed (SQLite `-wal` / `-shm` / `-journal`, the `.vec` sidecar,
// the sidecar's per-write temp files), so deleting only the path a
// test named leaves those siblings behind. Removing the whole directory takes
// them all.
//
// Two layers:
//
// 1. Per test. Suites carry the `.scratchDirectory` trait. It gives each test
//    case its own directory, published through `ScratchDirectory.current`, and
//    removes it when the test returns, fails, or throws.
// 2. Per process. Every per-test directory sits under one process root,
//    `<tmp>/synapsekit-tests-<pid>`. An `atexit` handler removes the root, so
//    a helper reached outside a scoped test still leaves nothing behind. A run
//    that dies before `atexit` (a trap, a kill) leaves its root; the next run
//    removes any root whose pid is not alive.
//
// The process layer is ScratchDirectory (ScratchDirectory.swift); the per-test
// layer is ScratchDirectoryTrait (ScratchDirectoryTrait.swift) and its
// `.scratchDirectory` spelling (Trait+ScratchDirectory.swift).

/// A fresh, unique path `<prefix>-<uuid>.<suffix>` inside the running test's
/// scratch directory. Nothing is created at the path; the caller (or the code
/// under test) does. `suffix` may hold several dot-separated parts
/// (`"vectors.vec"`).
func scratchURL(_ prefix: String, _ suffix: String) -> URL {
    ScratchDirectory.active
        .appendingPathComponent("\(prefix)-\(UUID().uuidString).\(suffix)")
}

// MARK: - Scratch storage

// Tests run on the REAL persistent backend (on-disk SQLite), never the in-RAM
// backend. InMemoryStorage preserves the inserted semantic TypedValues
// (.uuid/.timestamp) on read, while SQLite — the backend production and the
// gauntlet actually use, and the on-disk equivalent of MemPalace's Chroma —
// hands back the primitive forms (.text/ISO-8601 text), so the in-RAM backend
// would hide reopen decode failures. One scratch SQLite file per call, inside
// the running test's scratch directory, so its `-wal` / `-shm` siblings are
// removed with it.
func makeScratchStorage() throws -> any Storage {
    let url = scratchURL("synapsekit-test", "sqlite3")
    return try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0)))
}
