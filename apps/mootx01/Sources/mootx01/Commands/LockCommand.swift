// LockCommand.swift
//
// `mootx01 lock`: revoke every sensitivity grant at once (no authentication; locking is always permitted).

#if os(macOS)
import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore
import AriaMCP   // SensitivityTier
import SubstrateTypes

// MARK: - mootx01 lock

/// Revoke all active sensitivity grants immediately.
///
/// No authentication is required — locking reduces the user's own access and
/// is always permitted. Calls the daemon's `/api/control/lock`
/// endpoint.
struct LockCommand: AsyncParsableCommand {

    static let configuration = CommandConfiguration(
        commandName: "lock",
        abstract: "Revoke all sensitivity grants immediately (no authentication required)."
    )

    func run() async throws {
        let resolvedPort = MootPaths.resolvedResidentPort(dataDir: EstateCatalog.configurationDirectory)

        guard let url = URL(string: "http://127.0.0.1:\(resolvedPort)/api/control/lock"),
              let bodyData = "{}".data(using: .utf8) else {
            let text = "mootx01 lock: cannot construct lock request.\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }

        var request = URLRequest(url: url, timeoutInterval: 10)
        request.httpMethod = "POST"
        request.httpBody = bodyData
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("close", forHTTPHeaderField: "Connection")

        let (data, response) = try await URLSession.shared.data(for: request)
        guard let http = response as? HTTPURLResponse, http.statusCode == 200 else {
            let body = String(decoding: data, as: UTF8.self)
            let text = "mootx01 lock: daemon returned error: \(body)\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }

        print("mootx01 lock: all sensitivity grants revoked.")
    }
}

#endif
