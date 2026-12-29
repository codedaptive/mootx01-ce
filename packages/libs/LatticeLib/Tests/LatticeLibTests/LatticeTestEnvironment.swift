import Foundation
import Testing
@testable import LatticeLib

/// Isolates the process-global seed without opting shared novel-token recording
/// into file writes. Swift's lazy static initialization makes parallel suite
/// initializers wait for this entire sequence before accessing either singleton.
///
/// Lifecycle: the temp redirect is set once and stays set for the whole test
/// process, because any suite can resolve the default pool directory until the
/// runner finishes. An `atexit` handler deletes this process's temp base when
/// the runner calls `exit`, after the last test body has returned. A process
/// that ends without `exit` (a trap, a signal) leaves its base behind.
enum LatticeTestEnvironment {
    /// This process's temp base. `pool/` under it is the `LATTICE_POOL_DIR`
    /// redirect, and the default table artifact resolves beside `pool/`. The
    /// PID and UUID keep it apart from every other test process's base.
    private static let processBase = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
        .appendingPathComponent(
            "lattice_tests_\(ProcessInfo.processInfo.processIdentifier)_\(UUID().uuidString)",
            isDirectory: true)

    private static let preparation: Result<Void, Error> = Result {
        let key = "LATTICE_POOL_DIR"
        try #require(unsetenv(key) == 0, "must disable pool opt-in before initializing the shared cache")
        _ = LatticeLib.sharedNovelCache

        // Registered before the base exists, so the base is deleted at exit even
        // when a later step throws. A C function pointer cannot capture, so the
        // handler reaches the base through the static rather than a local.
        let registered = atexit { LatticeTestEnvironment.removeProcessBase() }
        try #require(registered == 0, "must register the exit-time cleanup before creating the temp base")

        let base = processBase
        let pool = base.appendingPathComponent("pool", isDirectory: true)
        try FileManager.default.createDirectory(at: pool, withIntermediateDirectories: true)
        try #require(setenv(key, pool.path, 1) == 0, "must redirect the writable table before seeding it")

        let artifactURL = NovelPoolSubmitter.tableArtifactURL()
        try #require(
            artifactURL.standardizedFileURL
                == base.appendingPathComponent("WordClassTable.json").standardizedFileURL,
            "the initial table artifact must resolve inside the temp base, got \(artifactURL.path)"
        )
        _ = WordClassTableCache.table
    }

    /// Keeps the redirect set for the process so later default-path accesses
    /// cannot fall back to the developer's real lattice directory.
    static func prepare() throws {
        try preparation.get()
    }

    /// Deletes this process's temp base; called only by the `atexit` handler.
    /// `LATTICE_POOL_DIR` keeps the temp redirect through exit: the variable
    /// ends with this process, so restoring or unsetting it would change
    /// nothing outside it, and would let a default-path access made during
    /// exit resolve the developer's real lattice directory.
    private static func removeProcessBase() {
        try? FileManager.default.removeItem(at: processBase)
    }
}
