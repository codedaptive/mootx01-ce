#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import ServingLib

func runProxy(
    http: String,
    probe: any ServingFrameTransport,
    forward: any ServingFrameTransport,
    input: any StdinFrameSource,
    output: any StdoutFrameSink,
    log: any StderrLineSink,
    sleeper: any ServingSleeper
) async throws {
    guard let url = URL(string: http),
          url.scheme == "http",
          let host = url.host,
          host == "127.0.0.1" || host == "localhost" || host == "::1" else {
        log.writeLine("mootx01 proxy: '--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got '\(http)'")
        throw ExitCode.failure
    }
    guard await proxyWaitForDaemon(endpoint: url, transport: probe, sleeper: sleeper, log: log, profile: .mootx01) else {
        try Task.checkCancellation()
        throw ExitCode.failure
    }
    await ProxyBridge(
        endpoint: url,
        transport: forward,
        input: input,
        output: output,
        log: log,
        profile: .mootx01,
        maxConcurrent: 16
    ).run()
}

#endif
