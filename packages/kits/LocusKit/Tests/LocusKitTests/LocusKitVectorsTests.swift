import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

/// Conformance runner for the LocusKit-surface vectors authored under
/// docs/validation/substrate_math_performance/test-harness/vectors/locuskit/.
///
/// The vectors carry an operation-sequence schema (see schema_note in
/// each JSON). Each case fires `inputs.ops` in order against a fresh
/// SQLite-backed Estate in a temporary file and asserts `expected_output.observations` in
/// order. Observations are compared byte-for-byte, within the canonical
/// encoding the observations use: content strings, room ids, UDC codes, ordered
/// id lists, state-active booleans, recall counts. The byte-for-byte rule keeps
/// the JSON vectors portable across ports.
///
/// The JSON locations are resolved by walking up from `#filePath`
/// until a directory containing
/// `docs/validation/substrate_math_performance/test-harness/vectors/locuskit/`
/// is found. This keeps the runner reusable from any worktree
/// without an environment variable.
@Suite("LocusKit vectors — parity runner over locuskit_* vectors", .scratchDirectory)
struct LocusKitVectorsTests {

    /// Resolve the directory holding the LocusKit vector JSONs by
    /// walking upward from `#filePath` until a directory is found that
    /// contains `docs/validation/substrate_math_performance/test-harness/vectors/locuskit/`.
    /// This works regardless of whether the test runner is invoked
    /// from the repo root, the LocusKit package root, or another
    /// nested working directory.
    private static func vectorsDir() -> URL {
        let needle = ["docs", "validation", "substrate_math_performance",
                      "test-harness", "vectors", "locuskit"]
        var url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        let fm = FileManager.default
        for _ in 0..<10 {
            var candidate = url
            for c in needle { candidate.appendPathComponent(c) }
            var isDir: ObjCBool = false
            if fm.fileExists(atPath: candidate.path, isDirectory: &isDir), isDir.boolValue {
                return candidate
            }
            let parent = url.deletingLastPathComponent()
            if parent.path == url.path { break }
            url = parent
        }
        // Fall back to an obviously-bogus path so the error message is
        // useful when the vectors directory genuinely cannot be found.
        return URL(fileURLWithPath: "/vectors-directory-not-found")
    }

    @Test("drawer_lifecycle vector — capture, withdraw, peek, recall observations match")
    func drawerLifecycle() async throws {
        try await runVectorFile(named: "drawer_lifecycle.json")
    }

    @Test("tunnel_traverse vector — addTunnel + tunnelsFrom/tunnelsTo observations match")
    func tunnelTraverse() async throws {
        try await runVectorFile(named: "tunnel_traverse.json")
    }

    @Test("kgfact_temporal vector — addKGFact + kgFactsForDrawer observations match")
    func kgFactTemporal() async throws {
        try await runVectorFile(named: "kgfact_temporal.json")
    }

    @Test("recall_stream vector — capture + recallPaged observations match")
    func recallStream() async throws {
        try await runVectorFile(named: "recall_stream.json")
    }

    // MARK: - Vector runner

    private func runVectorFile(named name: String) async throws {
        let url = Self.vectorsDir().appendingPathComponent(name)
        let data = try Data(contentsOf: url)
        let file = try JSONDecoder().decode(VectorFile.self, from: data)

        #expect(file.format_version == "1")
        #expect(file.case_count == file.cases.count)

        for c in file.cases {
            let runner = VectorRunner()
            try await runner.run(case: c, primitive: file.primitive)
        }
    }

}
