#if canImport(OSLog) && canImport(Darwin)
import Foundation
import ModelRuntimeKitProviders
import MootProductIdentity
import OSLog

/// The guard on every Core AI engine rung. A compile that met a Neural Engine
/// refusal is never cached or used under the engine's label; the next unit
/// loads afresh.
///
/// When the engine has no resources (`Code=54 "no ANE resources (transient;
/// retry)"`), Core AI does not throw: MPSGraph logs the refusal and compiles
/// the whole graph for the GPU instead, and that GPU program is cached under
/// the asset's entry and reused by every later load. The SDK offers no query
/// of the unit a graph landed on, so the refusal is read where it is
/// recorded: this process's own unified log (`OSLogStore`, current process),
/// subsystem `com.apple.metalperformanceshadersgraph`, which carries
/// `ANE load failed!` and `Full compile with ANE as preferred device failed.
/// Falling back to full compile on GPU.` for exactly the refused compiles
/// (measured: 8 of 8 refused loads, none of 16 clean ones; the `Code=54` text
/// itself goes to stderr only).
public enum CoreAIEngineGuard {
    /// The process's log messages of `subsystem` written at or after `since`.
    public typealias LogReader = @Sendable (_ since: Date) throws -> [String]

    /// The log subsystem that records a compile's engine refusal.
    public static let subsystem = "com.apple.metalperformanceshadersgraph"

    /// Why the process log cannot be trusted as read.
    public struct LogUnavailable: Error, CustomStringConvertible {
        public let description: String
    }

    /// This process's unified log: the MPSGraph lines written since `since`,
    /// read only once a canary written just before the read is found in it
    /// (an empty read proves nothing unless logging was live).
    public static let processLog: LogReader = { since in
        if loggingSwitchedOff(ProcessInfo.processInfo.environment["OS_ACTIVITY_MODE"]) {
            throw LogUnavailable(description: "OS_ACTIVITY_MODE switches the process log off")
        }
        let canary = "core-ai-engine-guard canary " + UUID().uuidString
        Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CoreAIEngineGuard")
            .log("\(canary, privacy: .public)")
        let store = try OSLogStore(scope: .currentProcessIdentifier)
        var sawCanary = false
        let messages: [String] = try store.getEntries(at: store.position(date: since)).compactMap { entry in
            guard let log = entry as? OSLogEntryLog, log.date >= since else { return nil }
            if log.subsystem == MootProductIdentity.Logging.subsystem, log.composedMessage == canary { sawCanary = true }
            return log.subsystem == subsystem ? log.composedMessage : nil
        }
        guard sawCanary else { throw LogUnavailable(description: "the canary written to the process log did not read back") }
        return messages
    }

    /// Whether an `OS_ACTIVITY_MODE` value switches the process log off
    /// (`disable` or `off`, any case, as measured); a fast path, the canary decides.
    public static func loggingSwitchedOff(_ mode: String?) -> Bool {
        guard let mode = mode?.lowercased() else { return false }
        return mode == "disable" || mode == "off"
    }

    /// The log the guard reads: `processLog`, or a scripted log a test binds
    /// for its own task tree (`$logReader.withValue`).
    @TaskLocal public static var logReader: LogReader = processLog

    public static func compile<T>(_ asset: URL, cacheRoot: URL = CoreAICompiledCache.defaultRoot,
                                  _ load: () async throws -> T) async throws -> T {
        let since = Date().addingTimeInterval(-0.05)
        let result: Result<T, any Error>
        let purgedAssets: Int?
        do {
            result = .success(try await load())
            purgedAssets = nil
        } catch let error where CoreAICompiledCache.isPurgedSpecialization(error) {
            purgedAssets = clearPurged(asset, cacheRoot: cacheRoot)
            result = .failure(error)
        } catch {
            result = .failure(error)
            purgedAssets = nil
        }
        let found: [String]
        let evidence: String?
        do {
            found = CoreAIEngineMarkers.markers(in: try logReader(since))
            evidence = found.first
        } catch {
            found = []
            evidence = "the process log could not be read: \(error)"
        }
        guard let evidence else { return try result.get() }
        let refusal = CoreAIEngineRefusal(asset: asset.lastPathComponent, evidence: evidence, markers: found,
                                          removedEntries: purgedAssets ?? clearEntry(of: asset, cacheRoot: cacheRoot))
        Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKitProviders")
            .error("\(refusal.description, privacy: .public)")
        throw refusal
    }
}
#endif
