import Foundation

public func proxyWaitForDaemon(
    endpoint: URL,
    transport: any ServingFrameTransport,
    sleeper: any ServingSleeper,
    log: any StderrLineSink,
    profile: ServingProfile
) async -> Bool {
    let probe = Data("{}".utf8)
    for attempt in 1...240 {
        if (try? await transport.post(probe, to: endpoint)) != nil {
            return true
        }
        if attempt == 10 {
            log.writeLine("\(profile.productName) proxy: daemon not up yet at \(endpoint.absoluteString) — waiting (large estates take ~30 s to start)")
        }
        if attempt < 240 {
            do {
                try await sleeper.sleep(for: .milliseconds(500))
            } catch {
                return false
            }
        }
    }
    log.writeLine("\(profile.productName) proxy: daemon not responding at \(endpoint.absoluteString) after 2 min — is \(profile.productName) running? (start with: \(profile.daemonStartCommand))")
    return false
}
