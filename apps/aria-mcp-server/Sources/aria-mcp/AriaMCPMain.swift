import Foundation
import AriaMCP
import CorpusKit
import CorpusKitProviders
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitPostgreSQL
import SynapseKit
import AriaResident

// Entry point for the ARIA_MCP server (stdio or loopback HTTP transport,
// selected by MOOTX01_HTTP_PORT).
//
// The estate is selected the way every mootx01 command selects one: through
// the estate catalog. No environment value names a database.
//
//   aria-mcp                       the catalog's active estate
//   aria-mcp --db <name>           a registered estate by name
//   aria-mcp --db <dir>/<name>     the registered estate whose directory is
//                                  `<dir>/<name>/`, under its registered
//                                  posture; when no registered record owns
//                                  that directory, a transient estate there,
//                                  attached for this process only
//   aria-mcp --in-memory           the selected estate served from the
//                                  in-memory backend as a TRANSIENT estate:
//                                  same protocol and algorithms, no
//                                  federation, no charters, gone at exit
//
// The record decides the backend. A SQLite record opens `estate.sqlite` in
// its directory under the posture the file requires (EstateOpenPosture: an
// existing encrypted estate loads its existing key and fails closed when it
// is missing; a registered estate is created encrypted unless its manifest
// declares plaintext; a transient estate is plaintext). A PostgreSQL record opens its connection string with a lazy
// pool; the first real I/O is the classifier's read of the database, so an
// unreachable server fails there, before the estate is opened and before any
// tool is dispatched.
//
// Registered estates are this machine's: their Ed25519 identity lives in the
// Keychain and they federate. Transient estates keep their identity in
// memory, never touch the Keychain, and never federate.
//
// `--in-memory` is always transient, whatever the record it selected says
// (ARIA_MCP_SERVER_SPEC §5 item 2): no Keychain identity, no federation, no
// charter seeding. Nothing survives the process, so there is no identity for a
// peer to address later and no charter map to outlive the run — and a
// benchmark RAM arm measures the pool it imported and nothing else. The
// catalog is still opened and the record still resolved, so a `--db` naming
// no estate is refused before the backend is chosen.
//
// The JSON-RPC wire surface (tools, schemas, methods) is the same on every
// backend. Clients do not know or care which backend is active.
//
// Per ARIA_MCP_SERVER_SPEC §9, stdout carries JSON-RPC frames and the --help usage
// text (`Arguments.usage`, printed by `run()` before any frame, which then exits); all logging routes through Logging.stderr.

@main
struct AriaMCPMain {
    static func main() async {
        await AriaMCPMain.run()
    }
}
