import Foundation

/// Finds the contract host built with the current test products, unless overridden.
public func contractHostBinary() -> URL? {
    if let envPath = ProcessInfo.processInfo.environment["MOOT_CONTRACT_TEST_DAEMON"],
       FileManager.default.isExecutableFile(atPath: envPath) {
        return URL(fileURLWithPath: envPath)
    }
    return firstTestProductAncestor {
        FileManager.default.isExecutableFile(atPath: $0.appendingPathComponent("mootx01-daemon-contract-host").path)
    }?.appendingPathComponent("mootx01-daemon-contract-host")
}
