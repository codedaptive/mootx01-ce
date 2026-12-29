import Foundation

extension DaemonShellMain {

    /// `run(arguments:extraCapabilities:residentActivate:)` with the output
    /// returned instead of printed, so tests judge exact bytes and the shells
    /// stay printable-only wrappers.
    public static func runCollecting(
        arguments: [String],
        extraCapabilities: [String] = [],
        residentActivate: (@Sendable () async -> (code: Int32, output: String))? = nil
    ) async -> (code: Int32, output: String) {
        guard let mode = arguments.first else {
            return (ExitCode.usage.rawValue, usageText)
        }
        switch mode {
        case "self-report":
            guard arguments.count == 1 else { return (ExitCode.usage.rawValue, usageText) }
            return (ExitCode.success.rawValue, ProviderSelfReport.canonicalReport())
        case "census":
            guard arguments.count == 1 else { return (ExitCode.usage.rawValue, usageText) }
            return runCensus()
        case "resident":
            guard arguments.count == 1 else { return (ExitCode.usage.rawValue, usageText) }
            if let activate = residentActivate {
                // Production run loop injected by MootCommunityDaemon.
                // The shell delegates; substance lives in CommunityResidentMain.
                return await activate()
            }
            // Honest refusal: no residentActivate supplied. The bundle plist is
            // written DISABLED, so launchd never spins.
            let refusal: [String: Any] = [
                "mode": "resident",
                "moduleDigest": ProviderSelfReport.moduleDigest(),
                "outcome": "resident-unavailable",
            ]
            let encoded = (try? JSONSerialization.data(withJSONObject: refusal, options: [.sortedKeys])) ?? Data()
            return (ExitCode.residentUnavailable.rawValue, String(decoding: encoded, as: UTF8.self))
        case "race":
            guard let options = RaceOptions(arguments: Array(arguments.dropFirst())) else {
                return (ExitCode.usage.rawValue, usageText)
            }
            return await runRace(options, extraCapabilities: extraCapabilities)
        case "owner-status":
            // Authenticated live-owner detection.
            // Reads K_install from the data-protection Keychain (entitlement
            // available only to the signed bundle subprocess — never to the CLI
            // process), resolves the App Group layout, reads and MAC-verifies
            // the descriptor + ProviderVersionVector, reads and MAC-verifies the
            // ProviderPreference, and emits one-line JSON with the outcome.
            //
            // Called exclusively by ProviderOwnershipProbe in MootInstallerCore
            // via DaemonBundle.runReadOnlyMode("owner-status", homeDirectory:).
            // The CLI process delegates authentication here because it has no
            // App Group or Keychain entitlements.
            guard arguments.count == 1 else { return (ExitCode.usage.rawValue, usageText) }
            return runOwnerStatus()
        default:
            return (ExitCode.usage.rawValue, usageText)
        }
    }

    private static let usageText = """
    usage: mootx01-daemon self-report
           mootx01-daemon census
           mootx01-daemon resident
           mootx01-daemon race --context <uuid> [--hold-ms <milliseconds>]
           mootx01-daemon owner-status
    """
}
