// ModelsCommandTests+Transfers.swift
//
// ModelsCommandTests: package URLs, manifest paths, symlinked and FIFO tarballs, and the
// https transfer's cap and status.

#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CryptoKit
import Foundation
import ModelRuntimeKit
import MootInstallerCore
@testable import Mootx01TestSupport
import Testing
@testable import mootx01
import FactExtractionKit
import GeniusLocusKit
import MootFactExtractorActivation

extension ModelsCommandTests {
    @Test("Package URLs and manifest paths read as in the Rust port")
    func packageURLsAndManifestPaths() async throws {
        #expect(ModelsManifest.packageURL("https://example.test/p.tar.gz") != nil)
        #expect(ModelsManifest.packageURL("file:///tmp/p%20q.tar.gz")?.path == "/tmp/p q.tar.gz")
        #expect(ModelsManifest.packageURL("file://localhost/tmp/p.tar.gz") != nil)
        for bad in ["https:///p", "http://example.test/p", "FILE:///tmp/p", "file://evil/p", "file:///tmp/p?x",
                    "file:///tmp/p#x", "file:///tmp/p%2", "file:///tmp/p%zz", "file://tmp/p"] {
            #expect(ModelsManifest.packageURL(bad) == nil, "\(bad)")
        }
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("manifest-link-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        try Data(#"{"schema_version":1,"packages":[]}"#.utf8).write(to: root.appendingPathComponent("models.json"))
        _ = try await ModelsManifest.load(root.appendingPathComponent("models.json").path)
        try FileManager.default.createSymbolicLink(at: root.appendingPathComponent("link.json"),
                                                   withDestinationURL: root.appendingPathComponent("models.json"))
        do {
            _ = try await ModelsManifest.load(root.appendingPathComponent("link.json").path)
            Issue.record("a symlinked manifest must be refused")
        } catch let error as ModelInstallError { #expect(error.reason.contains("is not a readable file")) }
    }

    @Test("A symlinked tarball is refused, as in Rust")
    func symlinkedTarballIsRefused() async throws {
        let setup = try Setup(Self.extractorFiles(receipt: Self.receipt(Self.weights)))
        let link = setup.root.appendingPathComponent("link.tar.gz")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: setup.entry.url)
        let entry = ModelsManifest.Entry(id: setup.entry.id, kind: .extractor, shape: nil, runtime: "coreai", url: link,
            sha256: setup.entry.sha256, weightsID: Self.weights, files: setup.entry.files, isDefault: true)
        guard case .refused(_, let reason) = await setup.installer.install(entry) else { Issue.record("refused"); return }
        #expect(reason.hasSuffix("link.tar.gz is not a regular file"))
    }

    /// The https path through a stand-in `URLProtocol` that states no length
    /// and sends past the cap: the counted transfer stops and leaves no file.
    @Test("An https transfer past its cap stops through the fetch")
    func httpsTransferPastItsCapStops() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("https-cap-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let destination = root.appendingPathComponent("download.tar.gz")
        do {
            try await CappedDownload.fetch(URL(string: "https://example.test/x.tar.gz")!, to: destination, cap: 1_000_000,
                                           protocolClasses: [UnstatedLengthProtocol.self])
            Issue.record("a transfer past its cap must stop")
        } catch let error as ModelInstallError {
            #expect(error.reason == "the transfer passed its cap of 1000000 bytes")
        }
        #expect(!FileManager.default.fileExists(atPath: destination.path))
        #expect(CappedDownload.fetchIdleTimeoutSeconds == 60)
    }

    /// Exactly HTTP 200 is kept: a 204 or a 404 is refused with its status and
    /// leaves no file (the 404 through the system fetch's https path, whose
    /// rewrapped refusal keeps the status), and a 200 keeps the body.
    @Test("Only an HTTP 200 answer is kept")
    func onlyAnHTTP200AnswerIsKept() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("https-status-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let refused = root.appendingPathComponent("download-204.tar.gz")
        do {
            try await CappedDownload.fetch(URL(string: "https://example.test/x.tar.gz")!, to: refused, cap: 1_000,
                                           protocolClasses: [NoContentProtocol.self])
            Issue.record("a 204 answer must be refused")
        } catch let error as ModelInstallError {
            #expect(error.reason == "the server answered 204")
            #expect(error.httpStatus == 204)
        }
        #expect(!FileManager.default.fileExists(atPath: refused.path))
        // A 404 is refused carrying its status (`httpStatus`), and the system
        // fetch's https path keeps it when it rewraps the reason, so the
        // required-model step can name the missing release.
        let missing = root.appendingPathComponent("download-404.tar.gz")
        do {
            try await ModelPackageInstaller.httpsFetch(URL(string: "https://example.test/x.tar.gz")!, missing, 1_000,
                                                       protocolClasses: [NotFoundProtocol.self])
            Issue.record("a 404 answer must be refused")
        } catch let error as ModelInstallError {
            #expect(error == ModelInstallError("the tarball could not be fetched: the server answered 404", httpStatus: 404))
        }
        #expect(!FileManager.default.fileExists(atPath: missing.path))
        let kept = root.appendingPathComponent("download-200.tar.gz")
        try await CappedDownload.fetch(URL(string: "https://example.test/x.tar.gz")!, to: kept, cap: 10_000_000,
                                       protocolClasses: [UnstatedLengthProtocol.self])
        #expect(try Data(contentsOf: kept).count == 48 * 64 * 1024)
    }

    /// A local tarball is opened once without following a link and checked on
    /// that descriptor: a FIFO is refused at once (never waited on), and a file
    /// over the cap is refused.
    @Test("A file tarball is checked on its one open")
    func fileTarballCheckedOnItsOneOpen() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("file-open-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let fifo = root.appendingPathComponent("fifo.tar.gz")
        #expect(mkfifo(fifo.path, 0o644) == 0)
        let destination = root.appendingPathComponent("copy.tar.gz")
        #expect(throws: ModelInstallError("the tarball \(fifo.path) is not a regular file")) {
            try ModelPackageInstaller.copyFileCapped(fifo, to: destination, cap: 10)
        }
        let big = root.appendingPathComponent("big.tar.gz")
        try Data(repeating: 1, count: 11).write(to: big)
        #expect(throws: ModelInstallError("the tarball is 11 bytes, more than its pinned files allow (10)")) {
            try ModelPackageInstaller.copyFileCapped(big, to: destination, cap: 10)
        }
        try Data(repeating: 1, count: 10).write(to: big)
        try await ModelPackageInstaller.systemFetch(big, destination, 10)
        #expect(try Data(contentsOf: destination) == Data(repeating: 1, count: 10))
    }
}
#endif
