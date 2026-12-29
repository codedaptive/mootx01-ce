import Foundation
import Testing
import MootDaemonProvider

// Swift half of the Rust twin: gate-liveness exits report this vector's digest.
// Changes to digestInput's inputs fail here until the vector is updated.
@Suite struct ProviderModuleDigestVectorTests {
    @Test func moduleDigestMatchesRustVector() throws {
        let vectorURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("rust/src/core/gate_liveness_exit/provider_module_digest.txt")
        let vector = try String(contentsOf: vectorURL, encoding: .utf8)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        #expect(ProviderSelfReport.moduleDigest() == vector)
    }
}
