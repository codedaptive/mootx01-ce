#if canImport(OSLog) && canImport(CoreAI)
import Foundation
import Testing
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("Core AI engine guard: purged specializations", .scratchDirectory)
struct CoreAIEngineGuardPurgeTests {

@Test("a purged specialization is purged through ModelRuntimeKit once and is not loaded again", arguments: [
    ("Foundation._GenericObjCError", 0),
    ("Foundation._GenericObjCError", 1),
    ("com.apple.CoreAI", 0),
])
func aPurgedSpecializationIsPurgedOnce(domain: String, code: Int) async throws {
    let fixture = try GuardFixture()
    defer { try? FileManager.default.removeItem(at: fixture.root) }
    let purged = domain == "Foundation._GenericObjCError" && code == 0
    let stand = PurgeDeleterStand()
    var calls = 0
    do {
        _ = try await CoreAIEngineGuard.$purgeDeleter.withValue(stand.delete) {
            try await CoreAIEngineGuard.$logReader.withValue(ScriptedLog(cleanCompile).reader) {
                try await CoreAIEngineGuard.compile(fixture.asset, cacheRoot: fixture.cacheRoot) { () throws -> String in
                    calls += 1
                    throw NSError(domain: domain, code: code, userInfo: ["attempt": calls])
                }
            }
        }
        Issue.record("a load that threw returned")
    } catch {
        let nsError = error as NSError
        #expect(nsError.domain == domain && nsError.code == code)
        #expect(nsError.userInfo["attempt"] as? Int == 1)
        #expect(!ModelProcessPolicy.isEngineRefusal(error))
        #expect(!EngineLoadPolicy.isRefusal(error))
    }
    #expect(calls == 1)
    #expect(FileManager.default.fileExists(atPath: fixture.entry.path) == !purged)
}

@Test("a purge with a logged refusal counts one or two purged assets", arguments: [
    (["encoder.aimodel"], 1),
    (["a.aimodel", "b.aimodel"], 2),
])
func aPurgeWithARefusalCountsOneOrTwoPurgedAssets(names: [String], expected: Int) async throws {
    let fixture = try GuardFixture()
    defer { try? FileManager.default.removeItem(at: fixture.root) }
    let (package, _) = try fixture.package(assets: names)
    let stand = PurgeDeleterStand()
    var calls = 0
    let refusal = await #expect(throws: CoreAIEngineRefusal.self) {
        try await CoreAIEngineGuard.$purgeDeleter.withValue(stand.delete) {
            try await CoreAIEngineGuard.$logReader.withValue(ScriptedLog(refusedCompile).reader) {
                try await CoreAIEngineGuard.compile(package, cacheRoot: fixture.cacheRoot) { () throws -> String in
                    calls += 1
                    throw NSError(domain: "Foundation._GenericObjCError", code: 0)
                }
            }
        }
    }
    #expect(refusal?.removedEntries == expected)
    #expect(refusal?.markers == refusedCompile)
    #expect(calls == 1)
}

@Test("the purge deleter is unset outside a binding: the purge runs ModelRuntimeKit's own deleter")
func thePurgeDeleterDefaultsToModelRuntimeKits() {
    #expect(CoreAIEngineGuard.purgeDeleter == nil)
}
}
#endif
