#if canImport(OSLog) && canImport(CoreAI)
import Foundation
import Testing
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("Core AI engine guard", .scratchDirectory)
struct CoreAIEngineGuardTests {

@Test("a compile whose log shows an engine refusal is discarded, its entry removed, and refused", arguments: [
    (refusedCompile, refusedCompile, refusedCompile[0]),
    ([refusedCompile[1], cleanCompile[0], refusedCompile[0]], [refusedCompile[1], refusedCompile[0]], refusedCompile[1]),
])
func aRefusedCompileIsNeverUsed(logged: [String], markers: [String], evidence: String) async throws {
    let fixture = try GuardFixture()
    defer { try? FileManager.default.removeItem(at: fixture.root) }
    let log = ScriptedLog(logged)
    do {
        _ = try await CoreAIEngineGuard.$logReader.withValue(log.reader) {
            try await CoreAIEngineGuard.compile(fixture.asset, cacheRoot: fixture.cacheRoot) { "a GPU program" }
        }
        Issue.record("a refused compile was returned")
    } catch let refusal as CoreAIEngineRefusal {
        #expect(refusal.asset == "encoder.aimodel" && refusal.removedEntries == 1)
        #expect(refusal.markers == markers)
        #expect(refusal.evidence == evidence)
        #expect(refusal.description.contains("transient"))
    }
    #expect(!FileManager.default.fileExists(atPath: fixture.entry.path))
}

@Test("a clean compile is returned and its entry kept; a load error without a refusal is that error")
func aCleanCompileIsUsed() async throws {
    let fixture = try GuardFixture()
    defer { try? FileManager.default.removeItem(at: fixture.root) }
    let clean = ScriptedLog(cleanCompile)
    let value = try await CoreAIEngineGuard.$logReader.withValue(clean.reader) {
        try await CoreAIEngineGuard.compile(fixture.asset, cacheRoot: fixture.cacheRoot) { "an engine program" }
    }
    #expect(value == "an engine program")
    #expect(FileManager.default.fileExists(atPath: fixture.entry.path))
    struct Broken: Error, Equatable {}
    let stand = PurgeDeleterStand()
    await #expect(throws: Broken()) {
        try await CoreAIEngineGuard.$purgeDeleter.withValue(stand.delete) {
            try await CoreAIEngineGuard.$logReader.withValue(clean.reader) {
                try await CoreAIEngineGuard.compile(fixture.asset, cacheRoot: fixture.cacheRoot) { () throws -> String in throw Broken() }
            }
        }
    }
    #expect(FileManager.default.fileExists(atPath: fixture.entry.path))
    let refusal = await #expect(throws: CoreAIEngineRefusal.self) {
        try await CoreAIEngineGuard.$purgeDeleter.withValue(stand.delete) {
            try await CoreAIEngineGuard.$logReader.withValue(ScriptedLog(refusedCompile).reader) {
                try await CoreAIEngineGuard.compile(fixture.asset, cacheRoot: fixture.cacheRoot) { () throws -> String in throw Broken() }
            }
        }
    }
    #expect(refusal?.removedEntries == 1)
    #expect(!FileManager.default.fileExists(atPath: fixture.entry.path))
    #expect(stand.calls.isEmpty)
}

@Test("a log that cannot be read is a refusal: the compile is never used unchecked")
func anUnreadableLogRefuses() async throws {
    let fixture = try GuardFixture()
    defer { try? FileManager.default.removeItem(at: fixture.root) }
    struct Unreadable: Error {}
    do {
        _ = try await CoreAIEngineGuard.$logReader.withValue({ _ in throw Unreadable() }) {
            try await CoreAIEngineGuard.compile(fixture.asset, cacheRoot: fixture.cacheRoot) { "unchecked" }
        }
        Issue.record("an unchecked compile was returned")
    } catch let refusal as CoreAIEngineRefusal {
        #expect(refusal.evidence.contains("could not be read"))
    }
}

@Test("a refused compile's entry is cleared in the named cache folder only")
func clearEntryClearsTheNamedFolderOnly() throws {
    let fixture = try GuardFixture()
    defer { try? FileManager.default.removeItem(at: fixture.root) }
    let hash = fixture.entry.lastPathComponent
    let named = fixture.cacheRoot.appendingPathComponent("26B5091g/com.example.corpuskit-guard-folder/\(hash)")
    let decoy = fixture.cacheRoot.appendingPathComponent("26B5091g/\(ProcessInfo.processInfo.processName)/\(hash)")
    try FileManager.default.createDirectory(at: named, withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: decoy, withIntermediateDirectories: true)
    let removed = CoreAIEngineGuard.clearEntry(of: fixture.asset, cacheRoot: fixture.cacheRoot,
        folderName: "com.example.corpuskit-guard-folder")
    #expect(removed == 1)
    #expect(!FileManager.default.fileExists(atPath: named.path))
    #expect(FileManager.default.fileExists(atPath: decoy.path))
}

/// The values that switch logging off are refused at once: the canary would not read back under them.
@Test("a log switched off is unreadable at once")
func loggingSwitchedOffValuesAreRefused() {
    for off in ["disable", "DISABLE", "off", "Off"] { #expect(CoreAIEngineGuard.loggingSwitchedOff(off), "\(off)") }
    for live in [nil, "default", "info", "debug"] { #expect(!CoreAIEngineGuard.loggingSwitchedOff(live)) }
}
}
#endif
