import CryptoKit
import Foundation
import Testing
@testable import ModelRuntimeKit

/// The install record, the weights ID, the JSON integer rule, and the
/// manager's check after a load.
@Suite("Installed model packages")
struct InstalledModelPackageTests {
    static let digest = "8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac"

    static func sha(_ data: Data) -> String { SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined() }

    static func temporaryDirectory() throws -> URL {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("installed-package-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url.resolvingSymlinksInPath()
    }

    @Test("A record round-trips and refuses float and invalid values")
    func recordRoundTrip() throws {
        let record = try InstalledModelPackage(id: "kgf-finders-v1", kind: "finder", runtime: "coreai", archiveSHA256: Self.digest,
            weightsID: "finders@\(Self.digest)", files: [.init(path: "b/x.bin", sha256: Self.digest, bytes: 3),
                                                         .init(path: "a.json", sha256: Self.digest, bytes: 0)])
        #expect(record.files.first?.path == "a.json")
        #expect(try InstalledModelPackage(data: record.encoded()) == record)
        let text = String(decoding: try record.encoded(), as: UTF8.self)
        for (from, to) in [(#""schema_version" : 1"#, #""schema_version" : 1.0"#), (#""schema_version" : 1"#, #""schema_version" : -1"#),
                           (#""schema_version" : 1"#, #""schema_version" : 4294967297"#), (#""bytes" : 3"#, #""bytes" : 3.0"#),
                           (#""bytes" : 3"#, #""bytes" : -3"#), (#""id" : "kgf-finders-v1""#, #""id" : "..\/x""#),
                           (#""path" : "a.json""#, #""path" : "..\/a.json""#)] {
            #expect(text.contains(from), "\(from)")
            #expect(throws: InstalledModelPackageError.self, "\(to)") {
                try InstalledModelPackage(data: Data(text.replacingOccurrences(of: from, with: to).utf8))
            }
        }
    }

    @Test func aRepeatedKeyKeepsItsFirstValue() throws {
        let json = #"{"schema_version":1,"id":"first","id":"second","kind":"finder","runtime":"coreai","archive_sha256":"\#(Self.digest)","weights_id":"name@\#(Self.digest)","files":[{"path":"first.bin","path":"second.bin","sha256":"\#(Self.digest)","bytes":1,"bytes":2}]}"#
        let record = try InstalledModelPackage(data: Data(json.utf8))
        #expect(record.id == "first")
        #expect(record.files.first?.path == "first.bin")
        #expect(record.files.first?.bytes == 1)
    }

    @Test("Verify refuses a tampered, an oversized, an extra or a symlinked file, before reading an oversized one")
    func verifyRefusesDifferences() throws {
        let directory = try Self.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        try FileManager.default.createDirectory(at: directory.appendingPathComponent("m"), withIntermediateDirectories: true)
        let weights = directory.appendingPathComponent("m/w.bin")
        try Data("weights".utf8).write(to: weights)
        let record = try InstalledModelPackage(id: "p", kind: "judge", runtime: "coreai", archiveSHA256: Self.digest,
            weightsID: "j@\(Self.digest)", files: [.init(path: "m/w.bin", sha256: Self.sha(Data("weights".utf8)), bytes: 7)])
        try record.encoded().write(to: directory.appendingPathComponent(InstalledModelPackage.fileName))
        try record.verify(directory: directory)
        #expect(try InstalledModelPackage.read(directory: directory) == record)

        try Data("weighTs".utf8).write(to: weights)
        #expect(throws: InstalledModelPackageError("m/w.bin does not match its pinned sha256")) { try record.verify(directory: directory) }
        try Data("weights and more".utf8).write(to: weights)
        #expect(throws: InstalledModelPackageError("m/w.bin is 16 bytes; the manifest pins 7")) { try record.verify(directory: directory) }
        try Data("weights".utf8).write(to: weights)
        try Data().write(to: directory.appendingPathComponent("extra"))
        #expect(throws: InstalledModelPackageError("model package holds extra, which its record does not list")) {
            try record.verify(directory: directory)
        }
        try FileManager.default.removeItem(at: directory.appendingPathComponent("extra"))
        try FileManager.default.createSymbolicLink(at: directory.appendingPathComponent("link"), withDestinationURL: weights)
        #expect(throws: InstalledModelPackageError("model package holds a symlink at link")) { try record.verify(directory: directory) }
    }

    @Test("A file changed while the backend loaded fails the session and unloads the backend")
    func postLoadCheck() async throws {
        let directory = try Self.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: directory) }
        let weights = directory.appendingPathComponent("weights.bin")
        try Data("weights".utf8).write(to: weights)
        let asset = ModelAsset(name: "weights.bin", path: weights.path, sha256: Self.sha(Data("weights".utf8)), bytes: 7)
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: "r", assets: [asset], tokenizerHash: "",
            architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v", supportedTaskKinds: ["classification"],
            languages: ["en"], inputLimit: 16, outputLimit: 0, installedBytes: 7, estimatedPeakBytes: 7)
        let descriptor = ModelPackageDescriptor(packageID: try draft.derivedPackageID(), checkpointRevision: "r",
            assets: [asset], tokenizerHash: "", architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v",
            supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 16, outputLimit: 0,
            installedBytes: 7, estimatedPeakBytes: 7)
        let backend = UnloadCountingBackend()
        // The factory changes the file after the manager's first check, as a
        // writer racing the load would.
        let factory = ChangingFactory(backend: backend, file: weights)
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .inline, factory: factory)
        try await manager.register(descriptor: descriptor)
        let lease = try await manager.reserve(request: RuntimeReserveRequest(ownerID: "o", packageID: descriptor.packageID,
            priority: .foreground, requestBytes: 0, deadline: Date(timeIntervalSinceNow: 60)))
        do {
            _ = try await manager.session(packageID: descriptor.packageID, reservation: lease)
            Issue.record("a file changed during the load must fail the session")
        } catch let failure as RuntimeFailure {
            #expect(failure == .assetMismatch)
        }
        #expect(await backend.unloads == 1)
        #expect(await manager.status(now: Date()).physicalCopies == 0)
        await manager.release(reservation: lease)
    }
}

private actor UnloadCountingBackend: ModelRuntimeBackend {
    var unloads = 0
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.unsupportedPackage }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.unsupportedPackage }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async { unloads += 1 }
}

private struct ChangingFactory: ModelRuntimeBackendFactory {
    let backend: UnloadCountingBackend
    let file: URL
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        try Data("weighTs".utf8).write(to: file)
        return backend
    }
}
