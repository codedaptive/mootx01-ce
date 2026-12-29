import Testing
import GeniusLocusKit
@testable import aria_mcp

/// R-14 twins of Rust's `plaintext_creation_tests`, collecting the notice sink.
/// These tests do not exercise `run()` or its registered-only call-site gate.
@Suite("aria-mcp plaintext creation notice")
struct PlaintextCreationNoticeTests {

    /// The exact notice preserves the manifest path, including spaces and Unicode.
    @Test func newPlaintextDeclaredEmitsTheExactSwiftNotice() {
        for (path, expected) in [
            (
                "/estates/example/estate.json",
                "ARIA_MCP: creating estate UNENCRYPTED — its manifest /estates/example/estate.json declares plaintext. Run `mootx01 upgrade` to encrypt."
            ),
            (
                "/estates/notes été/estate.json",
                "ARIA_MCP: creating estate UNENCRYPTED — its manifest /estates/notes été/estate.json declares plaintext. Run `mootx01 upgrade` to encrypt."
            ),
        ] {
            var lines: [String] = []
            AriaMCPMain.reportPlaintextCreation(
                .newPlaintextDeclared, manifestPath: path, warn: { lines.append($0) })
            #expect(lines == [expected])
        }
    }

    /// Every other Swift posture is silent; pending state is a separate probe.
    @Test func otherPosturesEmitNoPlaintextCreationNotice() {
        let postures: [EstateOpenPosture.Posture] = [
            .newEncrypted, .existingEncrypted, .existingPlaintext,
        ]
        for posture in postures {
            var lines: [String] = []
            AriaMCPMain.reportPlaintextCreation(
                posture, manifestPath: "/estates/example/estate.json", warn: { lines.append($0) })
            #expect(lines.isEmpty)
        }
    }
}
