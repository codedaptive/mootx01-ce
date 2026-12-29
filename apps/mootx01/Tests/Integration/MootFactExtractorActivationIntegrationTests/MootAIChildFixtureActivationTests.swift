#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
@testable import FactExtractionKitProviders
import CorpusKitProviders
import Darwin
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import MootProductIdentity
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

/// Reads one request frame from stdin (its 4-byte big-endian length, then its
/// body); exits quietly at end of file. A scripted child reads each request
/// before it answers it, as `mootai` does.
private let nextFrame = #"next() { set -- $(/bin/dd bs=1 count=4 2>/dev/null | /usr/bin/od -An -tu1); "#
    + #"[ $# -eq 4 ] || exit 0; /bin/dd bs=1 count=$(( ($1 << 24) | ($2 << 16) | ($3 << 8) | $4 )) of=/dev/null 2>/dev/null; }; "#

/// Writes the acknowledgements a load-then-abort child sends, under `directory`:
/// the child resends a request a crashed child held to a fresh one, so the
/// loads are requests 1, 3 and 5 of three children (`ack1.bin`..`ack3.bin`).
private func abortingAcknowledgements(of packageID: String, in directory: URL) throws {
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    for (n, id) in [(1, 1), (2, 3), (3, 5)] {
        let url = directory.appendingPathComponent("ack\(n).bin")
        FileManager.default.createFile(atPath: url.path, contents: nil)
        let handle = try FileHandle(forWritingTo: url)
        try MootAIProtocol.write(
            MootAIProtocol.Response.acknowledgement(requestID: UInt64(id), packageID: packageID), to: handle)
        try handle.close()
    }
}

/// The script of a child that acknowledges the load of its package, then
/// aborts with SIGABRT on the next request, as Core AI does when the Neural
/// Engine refuses a cached program. `directory` holds the acknowledgements
/// and the count of children started.
private func abortingScript(_ directory: String) -> String {
    nextFrame + #"n=$(( $(/bin/cat "\#(directory)/n" 2>/dev/null || echo 0) + 1 )); echo $n > "\#(directory)/n"; "#
        + #"next; /bin/cat "\#(directory)/ack$n.bin"; next; kill -ABRT $$"#
}

/// A scripted `mootai` child that acknowledges each load of `packageID` and
/// aborts on the request after it (`abortingScript`).
private func abortingChild(acknowledging packageID: String, in root: URL,
                           onChildDeath: (@Sendable (ModelPackageDescriptor) -> Void)? = nil) throws
    -> MootAIChild {
    let directory = root.appendingPathComponent("aborting-\(UUID().uuidString)")
    try abortingAcknowledgements(of: packageID, in: directory)
    return try MootAIChild(executableURL: URL(fileURLWithPath: "/bin/sh"),
        argumentsPrefix: ["-c", abortingScript(directory.path)], onChildDeath: onChildDeath)
}

/// One request of `descriptor` through `manager`, as each consumer makes it:
/// a classification, or for LLMLingua a structured generation.
private func managerRequest(_ manager: ModelRuntimeManager, _ descriptor: ModelPackageDescriptor) async throws {
    try await manager.register(descriptor: descriptor)
    let deadline = Date().addingTimeInterval(30)
    let lease = try await manager.reserve(request: RuntimeReserveRequest(ownerID: UUID().uuidString,
        packageID: descriptor.packageID, priority: .background, requestBytes: 0, deadline: deadline))
    defer { Task { await manager.release(reservation: lease) } }
    let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
    if descriptor.supportedTaskKinds.contains("structured-generation") {
        _ = try await manager.generate(request: StructuredGenerationRequest(requestID: UUID(),
            renderedInput: Data(#"{"ids":[101,102]}"#.utf8), maximumOutputTokens: 2, deadline: deadline), session: session)
    } else {
        _ = try await manager.classify(request: ClassificationRequest(requestID: UUID(), text: "Ada wrote",
            labels: [RuntimeLabel(id: "a", text: "A")], multiLabel: true, taskRecipe: "r", limit: 1, deadline: deadline),
            session: session)
    }
}

@Suite("mootai activation with fixture processes")
struct MootAIChildFixtureActivationTests {
    @Test("a mootai child that aborts on a finder request gives the finders' typed error")
    func abortedChildOnAFinderRequestIsTyped() async throws {
        let selector = try FinderPackageFixture.make()
        defer { try? FileManager.default.removeItem(at: selector) }
        let package = try FactFinderPackage(directory: selector, runtime: "gliclass-coreai")
        let descriptors = try memberDescriptors(package)
        let first = try #require(descriptors[package.members[0].seed.name])
        let child = try abortingChild(acknowledging: first.packageID, in: selector)
        let finders = try RuntimeFactFinders(package: package, descriptors: descriptors,
                                             manager: manager(ChildFactory(child: child, judgeTemplate: nil)))
        await #expect(throws: FactExtractionError.unavailable("finder member: inferenceFailed")) {
            _ = try await finders.findPass(0, spans: ["Ada Lovelace was 36 when she died."])
        }
    }

    @Test("a mootai child that aborts on a judge request gives the judge's typed error")
    func abortedChildOnAJudgeRequestIsTyped() async throws {
        let selector = try FinderPackageFixture.make()
        defer { try? FileManager.default.removeItem(at: selector) }
        let template = try FactFinderPackage(directory: selector, runtime: "gliclass-coreai").templateSHA256
        let root = try stubJudge(templateSHA256: template)
        defer { try? FileManager.default.removeItem(at: root) }
        let descriptor = try FactJudgeRuntime.descriptor(package: try FactJudgePackage(directory: root, templateSHA256: template))
        let child = try abortingChild(acknowledging: descriptor.packageID, in: root)
        let judge = RuntimeFactJudge(descriptor: descriptor, manager: manager(ChildFactory(child: child, judgeTemplate: template)))
        await #expect(throws: FactExtractionError.inferenceFailed("judge model: inferenceFailed")) {
            _ = try await judge.score(FactJudgeCandidate(template: "age", variant: nil, fields: ["age": "36"]),
                                      spanText: "Ada Lovelace was 36 when she died.")
        }
    }

    /// The compiled-cache clear fails closed and stays in
    /// its root. A cache root that cannot be read, or a package directory that
    /// cannot be read, refuses (never "nothing to clear"); a version directory
    /// that is a link is not followed.
    @Test("the compiled-cache clear refuses what it cannot read and follows no link")
    func compiledCacheClearFailsClosed() throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("cache-clear-\(UUID().uuidString)")
        defer {
            for path in [root.appendingPathComponent("cache"), root.appendingPathComponent("package/locked")] {
                try? fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: path.path)
            }
            try? fm.removeItem(at: root)
        }
        let hash = Data((0..<32).map { UInt8($0) })
        let hex = hash.map { String(format: "%02x", $0) }.joined()
        let package = root.appendingPathComponent("package")
        try fm.createDirectory(at: package.appendingPathComponent("member/selector.aimodel"), withIntermediateDirectories: true)
        try hash.write(to: package.appendingPathComponent("member/selector.aimodel/main.hash"))
        let cache = root.appendingPathComponent("cache")
        let entry = cache.appendingPathComponent("25A1/mootx01/\(hex)")
        let outside = root.appendingPathComponent("outside/mootx01/\(hex)")
        for directory in [entry, outside] { try fm.createDirectory(at: directory, withIntermediateDirectories: true) }
        try fm.createSymbolicLink(at: cache.appendingPathComponent("evil"), withDestinationURL: root.appendingPathComponent("outside"))
        // A link is skipped: the real entry goes, the one the link points at stays.
        let removed = try CoreAICompiledCache.clear(package: package, root: cache)
        #expect(removed.map { $0.pathComponents.suffix(3) } == [["25A1", "mootx01", hex]])
        #expect(!fm.fileExists(atPath: entry.path))
        #expect(fm.fileExists(atPath: outside.path))
        // An unreadable cache root refuses, with the entry still there.
        try fm.createDirectory(at: entry, withIntermediateDirectories: true)
        try fm.setAttributes([.posixPermissions: 0], ofItemAtPath: cache.path)
        #expect(throws: CoreAICompiledCache.ClearError.self) { try CoreAICompiledCache.clear(package: package, root: cache) }
        try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: cache.path)
        #expect(fm.fileExists(atPath: entry.path))
        // An unreadable package directory refuses too.
        let locked = package.appendingPathComponent("locked")
        try fm.createDirectory(at: locked, withIntermediateDirectories: true)
        try fm.setAttributes([.posixPermissions: 0], ofItemAtPath: locked.path)
        #expect(throws: CoreAICompiledCache.ClearError.self) { try CoreAICompiledCache.clear(package: package, root: cache) }
        // A root that is a link is refused, naming why.
        let linkedRoot = root.appendingPathComponent("linked-cache")
        try fm.createSymbolicLink(at: linkedRoot, withDestinationURL: cache)
        try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: locked.path)
        do {
            _ = try CoreAICompiledCache.clear(package: package, root: linkedRoot)
            Issue.record("a linked root was cleared")
        } catch let error as CoreAICompiledCache.ClearError {
            #expect(error.description.contains("is not a real directory"))
        }
        // A root that does not exist holds nothing.
        try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: locked.path)
        #expect(try CoreAICompiledCache.clear(package: package, root: root.appendingPathComponent("none")) == [])
    }

    /// A `mootai` child that aborts on the standalone Arctic
    /// selector, the FDC classifier or LLMLingua gives each subsystem the typed
    /// error its in-process path gives for a failed model: the manager's
    /// `inferenceFailed` (the selector's `find`, the lattice scorer and the
    /// LLMLingua token scorer rethrow it). The child that died on the selector
    /// clears that package's compiled cache entries, under this test's fixture
    /// home (`CFFIXED_USER_HOME`), never the user's.
    @Test("a mootai child that aborts on the Arctic selector, the FDC classifier or LLMLingua gives each its typed error, and clears the package's cache",
          .enabled(if: ProcessInfo.processInfo.environment["CFFIXED_USER_HOME"] != nil, "set CFFIXED_USER_HOME to a fixture home"))
    func abortedChildOnTheOtherCoreAILoadsIsTyped() async throws {
        let fm = FileManager.default
        let home = try #require(ProcessInfo.processInfo.environment["CFFIXED_USER_HOME"])
        try #require(CoreAICompiledCache.defaultRoot.resolvingSymlinksInPath().path
            .hasPrefix(URL(fileURLWithPath: home).resolvingSymlinksInPath().path))
        let selector = try ArcticPackageFixture.make()
        defer { try? fm.removeItem(at: selector) }
        let hash = Data((0..<32).map { UInt8(200 - $0) })
        try hash.write(to: selector.appendingPathComponent("selector.aimodel/main.hash"))
        let entry = CoreAICompiledCache.defaultRoot.appendingPathComponent(
            "25A1/mootx01/" + hash.map { String(format: "%02x", $0) }.joined())
        try fm.createDirectory(at: entry, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: entry) }
        let descriptor = try ProcessModelRuntime.arcticSelectorDescriptor(directory: selector)
        let child = try abortingChild(acknowledging: descriptor.packageID, in: selector,
                                      onChildDeath: { ProcessModelRuntime.clearCompiledCache(after: $0) })
        let arctic = try RuntimeArcticFactSelector(directory: selector, descriptor: descriptor,
                                                   manager: manager(ChildFactory(child: child, judgeTemplate: nil)))
        await #expect(throws: RuntimeFailure.inferenceFailed) { _ = try await arctic.find(text: "age") }
        #expect(!fm.fileExists(atPath: entry.path))

        let root = fm.temporaryDirectory.appendingPathComponent("other-coreai-\(UUID().uuidString)")
        try fm.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let (fdc, lingua, _) = try otherCoreAIDescriptors(in: root)
        for descriptor in [fdc, lingua] {
            let dying = try abortingChild(acknowledging: descriptor.packageID, in: root)
            await #expect(throws: RuntimeFailure.inferenceFailed, "\(descriptor.architecture)") {
                try await managerRequest(manager(ChildFactory(child: dying, judgeTemplate: nil)), descriptor)
            }
        }
    }

    /// The child the product installs (`installMootAIChild`) clears a package's
    /// compiled cache when it dies on it. The `mootai` beside the given
    /// executable is a script here: it answers the selector's load and aborts on
    /// its classification, as Core AI does on a refused program; the selector's
    /// compiled cache entry, under this test's fixture home, is gone afterwards.
    @Test("the installed mootai child whose process aborts on a package clears that package's compiled cache",
          .enabled(if: ProcessInfo.processInfo.environment["CFFIXED_USER_HOME"] != nil, "set CFFIXED_USER_HOME to a fixture home"))
    func installedChildDeathClearsTheCache() async throws {
        let fm = FileManager.default
        let home = try #require(ProcessInfo.processInfo.environment["CFFIXED_USER_HOME"])
        try #require(CoreAICompiledCache.defaultRoot.resolvingSymlinksInPath().path
            .hasPrefix(URL(fileURLWithPath: home).resolvingSymlinksInPath().path))
        let selector = try ArcticPackageFixture.make()
        defer { try? fm.removeItem(at: selector) }
        let hash = Data((0..<32).map { UInt8(100 + $0) })
        try hash.write(to: selector.appendingPathComponent("selector.aimodel/main.hash"))
        let entry = CoreAICompiledCache.defaultRoot.appendingPathComponent(
            "25A1/mootx01-daemon/" + hash.map { String(format: "%02x", $0) }.joined())
        try fm.createDirectory(at: entry, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: entry) }
        let descriptor = try ProcessModelRuntime.arcticSelectorDescriptor(directory: selector)
        let frames = selector.appendingPathComponent("frames")
        try abortingAcknowledgements(of: descriptor.packageID, in: frames)
        let bin = selector.appendingPathComponent("bin")
        try fm.createDirectory(at: bin, withIntermediateDirectories: true)
        let script = MootProductIdentity.InstalledShare.mootaiExecutable(executableURL: bin.appendingPathComponent("mootx01"))
        try "#!/bin/sh\n\(abortingScript(frames.path))\n".write(to: script, atomically: true, encoding: .utf8)
        try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: script.path)
        let slot = ProcessModelRuntime.MootAIChildSlot()
        _ = try #require(ProcessModelRuntime.installMootAIChild(settingsDirectory: selector,
            executableURL: bin.appendingPathComponent("mootx01"), into: slot))
        let arctic = try RuntimeArcticFactSelector(directory: selector, descriptor: descriptor,
                                                   manager: manager(productFactory(slot)))
        await #expect(throws: RuntimeFailure.inferenceFailed) { _ = try await arctic.find(text: "age") }
        #expect(!fm.fileExists(atPath: entry.path))
    }
}
#endif
