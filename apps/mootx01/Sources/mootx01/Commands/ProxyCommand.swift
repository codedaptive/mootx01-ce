#if os(macOS)
import Foundation
import ArgumentParser

struct ProxyCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "proxy",
        abstract: "Proxy stdin JSON-RPC frames to the resident daemon over loopback HTTP (for Claude Desktop)."
    )

    @Option(name: .long, help: "Resident daemon base URL. Default: http://127.0.0.1:4242.")
    var http: String = "http://127.0.0.1:4242"

    static let forwardTimeout: TimeInterval = 3600
    static let probeTimeout: TimeInterval = 60

    static func forwardConfiguration() -> URLSessionConfiguration {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = forwardTimeout
        configuration.timeoutIntervalForResource = forwardTimeout
        return configuration
    }

    static func probeConfiguration() -> URLSessionConfiguration {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = probeTimeout
        return configuration
    }

    func run() async throws {
        try await runProxy(
            http: http,
            probe: URLSessionFrameTransport(session: URLSession(configuration: Self.probeConfiguration())),
            forward: URLSessionFrameTransport(session: URLSession(configuration: Self.forwardConfiguration())),
            input: StandardInputFrameSource(),
            output: StandardOutputFrameSink(),
            log: ProxyStderrLineSink(),
            sleeper: TaskSleeper()
        )
    }
}

#endif
