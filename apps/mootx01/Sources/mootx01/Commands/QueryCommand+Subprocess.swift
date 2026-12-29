// QueryCommand+Subprocess.swift
//
// The stdio subprocess path: one frame through a short-lived `mootx01 serve`.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore
import MootEstateOpen

extension QueryCommand {
    // MARK: - stdio subprocess path

    /// Spawn a short-lived `mootx01 serve [--db name]` subprocess and send one
    /// JSON-RPC frame through `McpOneShot.subprocessCall` (MootInstallerCore) —
    /// the shared handshake + one-frame machinery, which `mootx01 botlink` also uses.
    /// Accepts any JSON-RPC method frame; `query` itself always passes a
    /// `tools/call` frame with id 2.
    func subprocessCall(frame: String) async throws -> [String: Any] {
        // Resolve the absolute binary path from the bundle rather than argv[0].
        // CommandLine.arguments.first returns whatever the parent passed as argv[0],
        // which can be a relative path or a bare name controlled by the caller.
        // Bundle.main.executableURL gives the absolute, standardized path of the
        // running binary — immune to argv[0] manipulation.
        guard let execURL = Bundle.main.executableURL?.standardizedFileURL,
              execURL.path.hasPrefix("/") else {
            let text = "mootx01 query: cannot resolve absolute executable path for subprocess\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }
        var serveArgs = ["serve"]
        if let dbName = db {
            serveArgs.append(contentsOf: ["--db", dbName])
        }

        do {
            guard let obj = try await McpOneShot.subprocessCall(
                binaryPath: execURL.path,
                serveArgs: serveArgs,
                frame: frame,
                expectID: 2,
                clientName: "mootx01-query"
            ) else {
                // Unreachable with a non-nil expectID; kept for exhaustiveness.
                let text = "mootx01 query: no response received from serve subprocess\n"
                Mootx01Output.standardError(text) { fputs(text, stderr); return true }
                throw ExitCode.failure
            }
            return obj
        } catch let error as McpOneShotError {
            let text = "mootx01 query: \(error)\n"
            Mootx01Output.standardError(text) { fputs(text, stderr); return true }
            throw ExitCode.failure
        }
    }
}
