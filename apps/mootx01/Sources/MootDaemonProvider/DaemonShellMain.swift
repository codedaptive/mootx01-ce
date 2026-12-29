import Foundation

// MARK: - The shared shell entry and the canonical self-report
//
// the direct Developer-ID shell and the sandboxed bundled helper are
// THIN MAINS over this one module. Everything a shell does lives here, so the
// two targets compile identical substance and their self-reports are
// structurally identical — "parallel copies fail" enforced by there being
// nothing in a shell to diverge.
//
// Every mode runs to completion; no run loop starts here. The `resident`
// mode is the LaunchAgent contract's entry point. It runs the production loop
// only when the caller injects `residentActivate` (mootx01-daemon does), and
// otherwise fail-closes honestly with exit 4. The installer writes the daemon
// bundle plist DISABLED, then bootstraps it enabled.

/// The shared thin-shell entry point.
public enum DaemonShellMain {

    /// Exit codes, fixed and documented for the proof drivers.
    public enum ExitCode: Int32, Sendable {
        /// Success (self-report emitted; or race won and completed).
        case success = 0
        /// Unknown or malformed arguments.
        case usage = 64
        /// Ineligible — refused before the lock, zero side effects.
        case ineligible = 2
        /// Race lost — lock unavailable, zero side-effect callbacks.
        case lockLost = 3
        /// `resident` requested while estate hosting is not activated —
        /// an honest, documented refusal (INSTALLER_INTERFACE §daemon bundle).
        case residentUnavailable = 4
        /// Any other refusal.
        case failure = 1
    }

    /// Run one shell invocation.
    ///
    /// Modes:
    /// - `self-report` — print `ProviderSelfReport.canonicalReport` and exit.
    /// - `census` — read-only FILE-LEVEL census of the legacy default-estate
    ///   candidates and the canonical location: presence, size, digest, WAL
    ///   posture, encryption posture (SQLite magic header). Prints one JSON
    ///   line of class labels, digests, and the conservative disposition —
    ///   never a raw path. Creates nothing, checkpoints
    ///   nothing, mints nothing. The identity tier (estate UUID/schema)
    ///   requires the injected SQLite seam, which has no production
    ///   conformer here, so nonempty candidates classify UNVERIFIABLE and
    ///   the disposition hard-stops conservatively.
    /// - `resident` — the LaunchAgent contract's entry point. When
    ///   `residentActivate` is nil, fail-closes honestly (exit 4). When
    ///   `residentActivate` is provided, delegates to the
    ///   injected closure which brings up the full production run loop.
    ///   The installer writes the bundle plist DISABLED, then bootstraps it
    ///   enabled; `residentActivate` is the run loop the daemon executes.
    /// - `race --context <uuid> [--hold-ms <n>]` — proof mode: judge REAL
    ///   eligibility (reported honestly, never overridden), resolve the REAL
    ///   App Group root, then race for the provider lock inside the named
    ///   proof context with JOURNALING FAKE authorities (file-backed Keychain
    ///   fake, counting estate/bind/session fakes). The production
    ///   data-protection Keychain is NEVER touched in proof mode — minting
    ///   the production credential is licensed only by the production
    ///   pipeline (production lock layout + nil proof context).
    ///
    /// The context argument is a UUID NAME nested under the resolver-derived
    /// root — argv never supplies a path, and no mode deletes
    /// any one-use record (cleanup belongs to the driver that
    /// owns the context, not to a shell flag).
    ///
    /// - Parameters:
    ///   - arguments: The argv slice (drop the binary name before passing).
    ///   - extraCapabilities: Edition-owned capability tokens appended to the
    ///     provider configuration. The shared provider never hard-codes EE
    ///     capabilities; Community passes an empty list.
    ///   - residentActivate: Injected by `mootx01-daemon` to run
    ///     the production resident loop. When nil, `resident` mode returns
    ///     exit 4 (the honest refusal). The shell is the COMPOSITION
    ///     ROOT; MootDaemonProvider never imports MootCommunityDaemon — the
    ///     closure is the seam that keeps the dependency direction correct.
    /// - Returns: The process exit code; the caller passes it to `exit(2)`.
    public static func run(
        arguments: [String],
        extraCapabilities: [String] = [],
        residentActivate: (@Sendable () async -> (code: Int32, output: String))? = nil
    ) async -> Int32 {
        let (code, output) = await runCollecting(
            arguments: arguments,
            extraCapabilities: extraCapabilities,
            residentActivate: residentActivate
        )
        if !output.isEmpty { print(output) }
        return code
    }
}
