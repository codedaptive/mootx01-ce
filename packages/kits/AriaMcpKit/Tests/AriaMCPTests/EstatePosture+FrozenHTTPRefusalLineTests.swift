// Pins the frozen HTTP refusal line for each host.
import Testing
@testable import AriaMCP

@Suite("EstatePosture frozen HTTP refusal line")
struct EstatePostureFrozenHTTPRefusalLineTests {
    static let rows: [(host: String, expected: String)] = [
        ("mootx01 serve", "mootx01 serve fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT \u{2014} the resident daemon runs background workers. Serve a frozen estate over stdio."),
        ("aria-mcp", "aria-mcp fatal: --frozen / MOOTX01_FROZEN=1 cannot be combined with --http / MOOTX01_HTTP_PORT \u{2014} the resident daemon runs background workers. Serve a frozen estate over stdio."),
    ]

    @Test(arguments: rows)
    func frozenHTTPRefusalLine(_ row: (host: String, expected: String)) {
        #expect(Array(EstatePosture.frozenHTTPRefusalLine(host: row.host).utf8) == Array(row.expected.utf8))
    }
}
