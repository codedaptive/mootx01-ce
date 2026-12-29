import Foundation
import MootProductIdentity
import OSLog

/// stderr-bound logging.
///
/// ARIA_MCP_SPEC §6.1 reserves stdout for JSON-RPC frames; any
/// human-readable log line must go to stderr instead. OSLog on macOS
/// routes through the unified logging system (not stdout) by default,
/// so the Logger we expose is safe for diagnostics. The stderr handle
/// is also surfaced as a backup channel for the rare case where a
/// caller needs to print directly (e.g. write-side I/O failures
/// inside the stdio loop).
public enum Logging {

    /// Apple OSLog channel. Fleet-standard subsystem and a category
    /// scoped to this kit per CLAUDE.md. Exported for library
    /// consumers that want the unified-logging path; the server's own
    /// banners and stdio-loop diagnostics use `stderr` so they are
    /// visible to clients scraping the child process's stderr stream.
    public static let osLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "AriaMCP")

    /// The stderr writer. Use this when a message must appear in the
    /// process's stderr stream specifically (e.g. tools that scrape
    /// child-process output). All routine diagnostics should go to
    /// `osLog`, which is filterable and structured.
    public static let stderr = StderrLogger()
}
