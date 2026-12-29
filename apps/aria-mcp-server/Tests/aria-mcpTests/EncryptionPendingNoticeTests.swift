import Testing
@testable import GeniusLocusKit
@testable import aria_mcp

/// A Keychain probe failure stand-in with fixed text, so the test controls
/// what the unavailable-check warning names.
private struct ProbeTestError: Error, CustomStringConvertible {
    let description: String
}

/// Encryption-pending notice tests: `AriaMCPMain.reportEncryptionPending`
/// writes GeniusLocusKit's notice behind `ARIA_MCP warning: ` to its `warn`
/// sink when the estate is pending, and nothing when it is not. The sink is
/// the seam: `run()` passes `Logging.stderr.log`, these tests a collector.
@Suite("aria-mcp encryption pending notice")
struct EncryptionPendingNoticeTests {

    /// Pending: exactly one line, the library's notice under the warning
    /// prefix the Rust port also prints. Dropping the `warn` call, or
    /// hard-coding other text, makes this red.
    @Test func pendingEstateEmitsTheLibraryNotice() {
        var lines: [String] = []
        AriaMCPMain.reportEncryptionPending({ true }, warn: { lines.append($0) })
        #expect(lines == ["ARIA_MCP warning: \(EstateOpenPosture.encryptionPendingNotice)"])
        #expect(lines == ["ARIA_MCP warning: encryption pending: run mootx01 upgrade"])
    }

    /// Not pending: nothing at all. Emitting unconditionally makes this red.
    @Test func estateNotPendingEmitsNothing() {
        var lines: [String] = []
        AriaMCPMain.reportEncryptionPending({ false }, warn: { lines.append($0) })
        #expect(lines.isEmpty)
    }

    /// A failed probe is not reported as "nothing pending": one warning line
    /// names the error, and the call returns normally so the open goes ahead.
    @Test func failedProbeEmitsOneWarningAndDoesNotThrow() {
        var lines: [String] = []
        AriaMCPMain.reportEncryptionPending(
            { throw ProbeTestError(description: "keychain locked") },
            warn: { lines.append($0) })
        #expect(lines == ["ARIA_MCP warning: encryption pending check unavailable: keychain locked"])
    }
}
