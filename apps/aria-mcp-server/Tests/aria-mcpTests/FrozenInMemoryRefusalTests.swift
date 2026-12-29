import Testing
import AriaMCP
@testable import aria_mcp

@Suite("aria-mcp frozen in-memory and HTTP refusal")
struct FrozenInMemoryRefusalTests {
    private static let refusal = "ARIA_MCP fatal: frozen mode requires an existing estate over stdio."

    @Test func frozenInMemoryIsRefusedWithTheExactLine() {
        let posture = EstatePosture.resolve(frozenFlag: false, environment: ["MOOTX01_FROZEN": "1"])
        #expect(posture == .frozen)
        #expect(AriaMCPMain.frozenInMemoryOrHTTPRefusal(
            frozen: posture == .frozen, inMemory: true, httpPort: nil
        ) == Self.refusal)
    }

    @Test func liveInMemoryIsNotRefused() {
        #expect(AriaMCPMain.frozenInMemoryOrHTTPRefusal(
            frozen: false, inMemory: true, httpPort: nil
        ) == nil)
    }

    /// A live serve is never refused for an HTTP port, with or without `--in-memory`.
    /// Rust's twin is `live_with_http_port_is_not_refused`.
    @Test func liveWithHTTPPortIsNotRefused() {
        #expect(AriaMCPMain.frozenInMemoryOrHTTPRefusal(
            frozen: false, inMemory: false, httpPort: "8080"
        ) == nil)
        #expect(AriaMCPMain.frozenInMemoryOrHTTPRefusal(
            frozen: false, inMemory: true, httpPort: "8080"
        ) == nil)
    }

    @Test func frozenWithHTTPPortIsRefused() {
        #expect(AriaMCPMain.frozenInMemoryOrHTTPRefusal(
            frozen: true, inMemory: false, httpPort: "8080"
        ) == Self.refusal)
    }

    @Test func frozenWithEmptyHTTPPortIsNotRefused() {
        for port in ["", nil] as [String?] {
            #expect(AriaMCPMain.frozenInMemoryOrHTTPRefusal(
                frozen: true, inMemory: false, httpPort: port
            ) == nil)
        }
    }
}
