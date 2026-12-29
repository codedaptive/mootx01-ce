import Foundation
import Testing

// MARK: - Scratch directories
//
// A test in a suite carrying the `.scratchDirectory` trait writes its files
// inside its own scratch directory, not loose in the temp dir. The code under
// test derives sibling files from the path it is handed (SQLite `-wal` /
// `-shm` / `-journal`, the `.tmp` file a write-then-rename leaves behind), so
// deleting only the path a test named leaves those siblings behind. Removing
// the whole directory takes them all.
//
// Two layers:
//
// 1. Per test. Suites carry the `.scratchDirectory` trait. It gives each test
//    case its own directory, published through `ScratchDirectory.current`, and
//    removes it when the test returns, records a failure, or throws.
// 2. Per process. Every per-test directory sits under one process root,
//    `<tmp>/ariamcp-tests-<pid>`. An `atexit` handler removes the root, so a
//    helper reached outside a scoped test still leaves nothing behind. A run
//    that dies before `atexit` (a trap, a kill) leaves its root; the next run
//    removes any root whose pid is not alive.
//
// The AriaResidentTests, AriaMCPIntegrationTests, AriaResidentIntegrationTests,
// and AriaMCPValidationTests targets each carry their own copy of this
// plumbing (ScratchDirectory.swift, ScratchDirectoryTrait.swift,
// Trait+ScratchDirectoryTrait.swift and scratchURL.swift here; the same four
// files in each other target except AriaResidentIntegrationTests, which has no
// scratchURL.swift), with the prefixes `ariaresident-tests-`,
// `ariamcp-integration-tests-`, `ariaresident-integration-tests-` and
// `ariamcp-validation-tests-`.
// Targets that run in one process must have different prefixes: a shared
// prefix would let one target's sweep or `atexit` handler remove another
// target's live root.

/// Scratch-directory plumbing for the AriaMcpKit test target.
enum ScratchDirectory {
    /// The scratch directory of the running test case, set by the
    /// `.scratchDirectory` trait. `nil` outside a scoped test.
    @TaskLocal static var current: URL?

    /// Name prefix of every process root. The pid follows it, so the stale
    /// sweep can tell a live run's root from a dead one's.
    static let rootPrefix = "ariamcp-tests-"

    /// The process root. Created on first use, which also sweeps the roots of
    /// dead runs and registers the exit-time removal of this one.
    static let processRoot: URL = {
        let fm = FileManager.default
        let tmp = fm.temporaryDirectory
        sweepDeadRoots(in: tmp)
        let root = tmp.appendingPathComponent(
            "\(rootPrefix)\(getpid())", isDirectory: true)
        try? fm.createDirectory(at: root, withIntermediateDirectories: true)
        // A C function pointer cannot capture, so the handler recomputes the
        // same path from the pid rather than closing over `root`.
        atexit {
            let root = FileManager.default.temporaryDirectory.appendingPathComponent(
                "\(ScratchDirectory.rootPrefix)\(getpid())", isDirectory: true)
            try? FileManager.default.removeItem(at: root)
        }
        return root
    }()

    /// Creates a fresh, uniquely named directory under the process root.
    static func make() throws -> URL {
        let dir = processRoot.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    /// The directory new scratch files go in: the running test's own
    /// directory when the trait scoped it, the process root otherwise.
    static var active: URL {
        current ?? processRoot
    }

    /// Removes the root of every earlier run whose process does not exist.
    /// `kill(pid, 0)` failing with `ESRCH` is the "no such process" answer; a
    /// live run (including a concurrent one in another worktree) keeps its root.
    private static func sweepDeadRoots(in tmp: URL) {
        let fm = FileManager.default
        guard let names = try? fm.contentsOfDirectory(atPath: tmp.path) else { return }
        for name in names where name.hasPrefix(rootPrefix) {
            guard let pid = Int32(name.dropFirst(rootPrefix.count)),
                  pid != getpid() else { continue }
            if kill(pid, 0) != 0 && errno == ESRCH {
                try? fm.removeItem(at: tmp.appendingPathComponent(name, isDirectory: true))
            }
        }
    }
}
