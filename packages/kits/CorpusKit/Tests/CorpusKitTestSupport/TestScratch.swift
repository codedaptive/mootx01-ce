import Foundation
import Testing

/// Per-test-case scratch space under the system temp directory.
///
/// A suite or test that writes to disk carries the `.scratchDirectory` trait.
/// The trait gives each test case its own directory and removes it, with
/// everything inside, when the test case ends: on pass, on a failed
/// expectation, and on a thrown error. SQLite files placed in it take their
/// `-wal` / `-shm` siblings with them. A test that closes and reopens a path
/// keeps it for the whole test case, because removal happens only at the end.
public enum TestScratch {
    /// The current test case's directory, bound by `ScratchDirectoryTrait`.
    @TaskLocal public static var scope: URL?

    /// The current test case's scratch directory, created on first use.
    ///
    /// Outside a `.scratchDirectory` scope this records a test issue, so the
    /// missing trait fails the test rather than leaking silently, and returns
    /// a directory that nothing removes.
    public static var directory: URL {
        let fm = FileManager.default
        guard let dir = scope else {
            Issue.record("TestScratch.directory used outside a .scratchDirectory scope; add the trait to the suite")
            let unscoped = fm.temporaryDirectory
                .appendingPathComponent("corpuskit-unscoped-\(UUID().uuidString)", isDirectory: true)
            try? fm.createDirectory(at: unscoped, withIntermediateDirectories: true)
            return unscoped
        }
        try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }
}
