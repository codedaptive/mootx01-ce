// BotLinkWiring.swift
//
// Botlink's transport resolution (loopback HTTP or serve subprocess) and outcome emission.

import ArgumentParser
import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import GeniusLocusKit
import MootInstallerCore

/// Shared wiring: transport resolution and outcome emission.
enum BotLinkWiring {

    /// Print the outcome's single JSON value (if any) to stdout and exit
    /// with its code. stdout is machine JSON only — diagnostics stay on
    /// stderr (the serve subprocess inherits stderr through McpOneShot, so
    /// its banners can never contaminate stdout).
    static func emit(_ outcome: BotLinkOutcome) throws {
        if let json = outcome.stdoutJSON {
            print(BotLink.serializeStdout(json))
        }
        if outcome.exitCode != 0 {
            throw ExitCode(outcome.exitCode)
        }
    }

    /// Resolve the transport per the transport-select rules.
    ///
    /// 1. `--http` (when present) is loopback-validated FIRST; a rejected
    ///    URL prints `{"ok":false,"error":…}` and exits 64 without any
    ///    request being constructed (fails CLOSED).
    /// 2. `--db` absent + 250 ms probe finds the daemon → stateless HTTP.
    /// 3. Otherwise → serve subprocess via McpOneShot.
    static func transport(options: BotLinkOptions) throws -> BotLinkTransport {
        var overrideURL: URL?
        if let http = options.http {
            guard let url = BotLink.validateLoopbackHTTP(http) else {
                try emit(BotLinkOutcome(
                    stdoutJSON: [
                        "ok": false,
                        "error": "'--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got '\(http)'",
                    ],
                    exitCode: 64
                ))
                // emit always throws for a non-zero exit; this is unreachable.
                throw ExitCode(64)
            }
            overrideURL = url
        }

        if options.db == nil {
            let url = overrideURL
                ?? URL(string: "http://127.0.0.1:\(MootPaths.resolvedResidentPort(dataDir: EstateCatalog.configurationDirectory))/")!
            // Probe the resolved port (default 4242, or the --http override's
            // port); 250 ms then fall through to the subprocess immediately —
            // no proxy-style multi-minute wait.
            if McpLoopback.daemonAlive(port: url.port ?? MootPaths.defaultResidentPort) {
                return httpTransport(url: url)
            }
        }
        return stdioTransport(db: options.db)
    }

    /// The stateless loopback HTTP transport: POST one frame, parse one
    /// response object.
    private static func httpTransport(url: URL) -> BotLinkTransport {
        // Long tool calls are legitimate: lens/synthesis operations on a
        // large estate run for minutes. URLSession's DEFAULT 60 s request
        // timeout would kill them mid-flight — the cloud agent owns its own
        // timeout policy; this hop must not impose a shorter one.
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 3600
        config.timeoutIntervalForResource = 3600
        let session = URLSession(configuration: config)

        return BotLinkTransport(
            kind: "http",
            // Attribution shows the base URL without a trailing path.
            endpoint: url.absoluteString.hasSuffix("/")
                ? String(url.absoluteString.dropLast())
                : url.absoluteString
        ) { frame, expectID in
            var request = URLRequest(url: url)
            request.httpMethod = "POST"
            request.httpBody = frame.data(using: .utf8)
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
            request.setValue("close", forHTTPHeaderField: "Connection")

            let (data, response) = try await session.data(for: request)
            guard let http = response as? HTTPURLResponse else {
                throw BotLinkTransportError.nonJSONResponse
            }
            if expectID == nil {
                // Notification: the daemon acks with an empty 202; there is
                // no response frame to parse.
                return nil
            }
            guard (200...299).contains(http.statusCode) else {
                throw BotLinkTransportError.httpStatus(http.statusCode)
            }
            guard let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
                throw BotLinkTransportError.nonJSONResponse
            }
            return obj
        }
    }

    /// The serve-subprocess transport, through the same McpOneShot seam
    /// `query` uses.
    private static func stdioTransport(db: String?) -> BotLinkTransport {
        var serveArgs = ["serve"]
        if let db {
            serveArgs.append(contentsOf: ["--db", db])
        }
        return BotLinkTransport(kind: "stdio", endpoint: nil) { frame, expectID in
            // Resolve the absolute binary path from the bundle rather than
            // argv[0]: argv[0] is caller-controlled (and under the
            // mootx01-botLink symlink it isn't even the binary's name).
            guard let execURL = Bundle.main.executableURL?.standardizedFileURL,
                  execURL.path.hasPrefix("/") else {
                throw BotLinkTransportError.cannotResolveBinary
            }
            return try await McpOneShot.subprocessCall(
                binaryPath: execURL.path,
                serveArgs: serveArgs,
                frame: frame,
                expectID: expectID,
                clientName: "mootx01-botlink"
            )
        }
    }
}
