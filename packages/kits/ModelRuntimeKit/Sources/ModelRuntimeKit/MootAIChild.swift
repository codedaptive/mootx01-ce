#if os(macOS)
import Foundation
import Synchronization

public actor MootAIChild {
    public nonisolated let executableURL: URL
    let argumentsPrefix: [String]
    let limits: MootAIChildLimits
    let uptime: @Sendable () -> TimeInterval
    let onChildDeath: (@Sendable (ModelPackageDescriptor) -> Void)?
    let requestIDs = MootAIRequestIDs()
    nonisolated let children = Mutex<[MootAIChildKey: MootAIModelChild]>([:])

    var hosting = MootAIHosting()
    var hostedParts: [MootAIChildKey: MootAIHostingPart] = [:]

    public init(executableURL: URL, argumentsPrefix: [String] = ["serve"], limits: MootAIChildLimits = .standard,
                uptime: @escaping @Sendable () -> TimeInterval = { ProcessInfo.processInfo.systemUptime },
                onChildDeath: (@Sendable (ModelPackageDescriptor) -> Void)? = nil) throws {
        guard executableURL.isFileURL, MootAIChild.isExecutableFile(executableURL),
              !argumentsPrefix.isEmpty else {
            throw MootAIFailure.unavailable("mootai executable is unavailable")
        }
        self.executableURL = executableURL
        self.argumentsPrefix = argumentsPrefix
        self.limits = limits
        self.uptime = uptime
        self.onChildDeath = onChildDeath
    }
}
#endif
