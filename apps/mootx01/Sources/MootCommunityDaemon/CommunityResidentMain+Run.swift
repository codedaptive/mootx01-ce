// CommunityResidentMain+Run.swift
// The resident entry point: the frozen-posture refusal, then the production loop or resident-unavailable.

import Foundation
import AriaResident
import AriaMCP
import MootDaemonProvider
import MootProductIdentity
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite
import LocusKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
#if canImport(Security)
import Security
#endif

extension CommunityResidentMain {
    /// Run the production resident loop.
    ///
    /// On non-Darwin platforms or when the Security framework is absent, a non-frozen
    /// start returns exit 4 (residentUnavailable) immediately. On macOS with Security, activates
    /// the provider and serves on loopback until SIGTERM.
    ///
    /// A frozen posture in the process environment (MOOTX01_FROZEN=1) is refused first, on every platform: the
    /// refusal line goes to stderr and the result is exit 1 with a startup-failed
    /// report whose reason is that line, before the port is bound or the estate opened.
    ///
    /// This binary contains NO env-var bypass paths. Contract-test headless mode
    /// lives in the dedicated mootx01-daemon-contract-host executable, whose debug
    /// build the ContractDaemonHarness spawns (a release build of it refuses at
    /// start). activate, the provider lock, and Keychain
    /// custody are always exercised here.
    public static func run(
        additionalCapabilities: [String] = [],
        firstPartyToolHost: (any FirstPartyToolHost)? = nil,
        firstPartyProvider: (any FirstPartyProvider)? = nil,
        applicationServiceFactory: (@Sendable (CommunityEstateHost, URL) async throws -> any FirstPartyApplicationService)? = nil
    ) async -> (code: Int32, output: String) {
        if let refusal = FrozenResidentRefusal.refusal(environment: ProcessInfo.processInfo.environment) {
            try? FileHandle.standardError.write(contentsOf: Data((refusal + "\n").utf8))
            return (DaemonShellMain.ExitCode.failure.rawValue, encodedFailure(refusal))
        }
        #if canImport(Security)
        return await runProduction(
            additionalCapabilities: additionalCapabilities,
            firstPartyToolHost: firstPartyToolHost,
            firstPartyProvider: firstPartyProvider,
            applicationServiceFactory: applicationServiceFactory
        )
        #else
        let refusal: [String: Any] = [
            "mode": "resident",
            "moduleDigest": ProviderSelfReport.moduleDigest(),
            "outcome": "resident-unavailable",
        ]
        let encoded = (try? JSONSerialization.data(
            withJSONObject: refusal, options: [.sortedKeys]
        )) ?? Data()
        return (
            DaemonShellMain.ExitCode.residentUnavailable.rawValue,
            String(decoding: encoded, as: UTF8.self)
        )
        #endif
    }

    static func encodedFailure(_ reason: String) -> String {
        let obj: [String: Any] = [
            "mode": "resident",
            "moduleDigest": ProviderSelfReport.moduleDigest(),
            "outcome": "startup-failed",
            "reason": reason,
        ]
        guard let data = try? JSONSerialization.data(
            withJSONObject: obj, options: [.sortedKeys]
        ) else { return #"{"outcome":"startup-failed"}"# }
        return String(decoding: data, as: UTF8.self)
    }
}
