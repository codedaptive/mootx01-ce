import Testing
import Foundation
@testable import aria_mcp
import GeniusLocusKit

/// The frozen posture never writes (ARIA_MCP_SERVER_SPEC §7 item 3), and a
/// PostgreSQL open writes, so `run()` refuses the combination before it builds the PostgreSQL storage.
/// `frozenPostgreSQLRefusal` carries that decision; these tests pin it without
/// a server or a process exit.
@Suite("aria-mcp frozen PostgreSQL refusal")
struct FrozenPostgreSQLTests {

    private static let postgres = EstateBackend.postgresql(
        connectionString: "postgresql://user:secret@127.0.0.1:1/never")

    /// Frozen with a PostgreSQL record is refused with the contract's exact
    /// text. A mutation that drops the `frozen` guard, or the backend match,
    /// turns this red.
    @Test func frozenPostgreSQLRecordIsRefusedWithTheExactText() {
        let refusal = AriaMCPMain.frozenPostgreSQLRefusal(frozen: true, backend: Self.postgres)
        #expect(refusal == "ARIA_MCP fatal: frozen PostgreSQL open refused: a frozen serve never writes, and this open writes the estate's schema, manifest defaults and recall migrations before it serves")
    }

    /// A live PostgreSQL serve and a frozen SQLite serve are not refused here.
    @Test func otherCombinationsAreNotRefused() {
        #expect(AriaMCPMain.frozenPostgreSQLRefusal(frozen: false, backend: Self.postgres) == nil)
        #expect(AriaMCPMain.frozenPostgreSQLRefusal(frozen: true, backend: .sqlite) == nil)
        #expect(AriaMCPMain.frozenPostgreSQLRefusal(frozen: false, backend: .sqlite) == nil)
    }
}
