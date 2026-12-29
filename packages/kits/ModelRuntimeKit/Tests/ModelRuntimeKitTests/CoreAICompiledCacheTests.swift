#if canImport(Darwin)
import Foundation
import Testing
@testable import ModelRuntimeKitProviders

@Suite("Core AI compiled cache")
struct CoreAICompiledCacheTests {
    @Test("the cache folder uses the bundle identifier when present", arguments: [
        (bundleIdentifier: Optional("com.apple.dt.xctest.tool"), processName: "mootai", expected: "com.apple.dt.xctest.tool"),
        (bundleIdentifier: nil as String?, processName: "mootai", expected: "mootai"),
    ])
    func cacheFolderName(_ row: (bundleIdentifier: String?, processName: String, expected: String)) {
        #expect(CoreAICompiledCache.cacheFolderName(bundleIdentifier: row.bundleIdentifier, processName: row.processName) == row.expected)
    }

    struct PurgeRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let error: NSError?
        let purged: Bool
    }

    private struct PlainError: Error {}

    @Test("a purged specialization is exactly Foundation._GenericObjCError code 0", arguments: [
        PurgeRow(testDescription: "purge signature", error: NSError(domain: "Foundation._GenericObjCError", code: 0), purged: true),
        PurgeRow(testDescription: "same domain, code 1", error: NSError(domain: "Foundation._GenericObjCError", code: 1), purged: false),
        PurgeRow(testDescription: "other domain, code 0", error: NSError(domain: "com.apple.CoreAI", code: 0), purged: false),
        PurgeRow(testDescription: "a Swift error", error: nil, purged: false),
    ])
    func isPurgedSpecialization(_ row: PurgeRow) {
        let error: any Error = row.error ?? PlainError()
        #expect(CoreAICompiledCache.isPurgedSpecialization(error) == row.purged)
    }

    @Test("the product's process names are mootai, the CLI and the daemon")
    func productProcessNames() {
        #expect(CoreAICompiledCache.productProcessNames == ["mootai", "mootx01", "mootx01-daemon"])
    }
}
#endif
