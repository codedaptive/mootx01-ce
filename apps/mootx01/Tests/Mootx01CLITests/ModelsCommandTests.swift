#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import Foundation
import ModelRuntimeKit
import MootInstallerCore
import Mootx01TestSupport
import Testing
@testable import mootx01

@Suite("models install")
struct ModelsCommandTests {
    static let weights = ModelsManifestFixture.weights

    @Test("The manifest refuses float, negative and overflowing integers and invalid values")
    func manifestRules() throws {
        let pins = #"[{"path":"a","sha256":"8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac","bytes":1}]"#
        func entry(_ extra: String = "") -> String {
            #"{"id":"p","kind":"extractor","runtime":"coreai","url":"https://example.test/p.tar.gz","sha256":"8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac","weights_id":"\#(Self.weights)","files":\#(pins)\#(extra)}"#
        }
        let valid = #"{"schema_version":1,"packages":[\#(entry())]}"#
        #expect(try ModelsManifest(data: Data(valid.utf8)).packages.count == 1)
        for schema in ["1.0", "1e0", "-1", "4294967297", #""1""#, "true"] {
            #expect(throws: ModelInstallError.self, "schema_version \(schema)") {
                try ModelsManifest(data: Data(#"{"schema_version":\#(schema),"packages":[\#(entry())]}"#.utf8))
            }
        }
        for extra in [#","shape":"fact""#, #","default":"yes""#] {
            #expect(throws: ModelInstallError.self, "\(extra)") {
                try ModelsManifest(data: Data(#"{"schema_version":1,"packages":[\#(entry(extra))]}"#.utf8))
            }
        }
        for (from, to) in [("https://example.test", "http://example.test"), ("https://example.test", "file://evil.test"),
                           (#""bytes":1"#, #""bytes":1.0"#), (#""bytes":1"#, #""bytes":-1"#), ("best@", "best#"),
                           (#""kind":"extractor""#, #""kind":"selector""#), (#""id":"p""#, #""id":"../p""#)] {
            #expect(valid.contains(from))
            #expect(throws: ModelInstallError.self, "\(to)") {
                try ModelsManifest(data: Data(valid.replacingOccurrences(of: from, with: to).utf8))
            }
        }
        #expect(throws: ModelInstallError("models manifest lists a package id twice")) {
            try ModelsManifest(data: Data(#"{"schema_version":1,"packages":[\#(entry()),\#(entry())]}"#.utf8))
        }
    }

    static func runtimeManifest(_ runtime: String) -> Data {
        Data(#"{"schema_version":1,"packages":[{"id":"p","kind":"extractor","runtime":"\#(runtime)","url":"https://example.test/p.tar.gz","sha256":"8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac","weights_id":"\#(weights)","files":[{"path":"a","sha256":"8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac","bytes":1}],"default":true}]}"#.utf8)
    }

    @Test("A manifest accepts the onnx runtime")
    func manifestAcceptsTheOnnxRuntime() throws {
        let manifest = try ModelsManifest(data: Self.runtimeManifest("onnx"))
        #expect(manifest.packages.count == 1)
        #expect(manifest.packages.first?.runtime == "onnx")
    }

    static func defaultsManifest(_ packages: [(id: String, kind: String, runtime: String, isDefault: Bool)],
                                 weights: String = ModelsManifestFixture.weights) -> Data {
        let entries = packages.map { package in
            #"{"id":"\#(package.id)","kind":"\#(package.kind)","runtime":"\#(package.runtime)","url":"https://example.test/p.tar.gz","sha256":"8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac","weights_id":"\#(weights)","files":[{"path":"a","sha256":"8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac","bytes":1}],"default":\#(package.isDefault)}"#
        }.joined(separator: ",")
        return Data(#"{"schema_version":1,"packages":[\#(entries)]}"#.utf8)
    }

    static let baseAndAdapterCases: [(String, String, Bool, String?)] = [
        ("base", "onnx", false, nil),
        ("adapter", "onnx", false, nil),
        ("base", "candle", false, "models manifest entry p: a base runtime is coreai or onnx"),
        ("adapter", "candle", false, "models manifest entry p: an adapter runtime is coreai or onnx"),
        ("base", "onnx", true, nil),
        ("adapter", "coreai", true, nil),
        ("unknown", "onnx", false, "models manifest entry p: kind is not finder, extractor, judge, base or adapter")
    ]

    @Test("Base and adapter runtimes, defaults and weights digests", arguments: baseAndAdapterCases)
    func manifestBaseAndAdapterPackages(kind: String, runtime: String, isDefault: Bool, refusal: String?) throws {
        let entry = ("p", kind, runtime, isDefault)
        if let refusal {
            #expect(throws: ModelInstallError(refusal)) { try ModelsManifest(data: Self.defaultsManifest([entry])) }
            return
        }
        let data = Self.defaultsManifest([entry, ("q", kind, "coreai", false)],
            weights: "model@0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        let packages = try ModelsManifest(data: data).packages
        #expect(packages.map(\.runtime) == [runtime, "coreai"])
        #expect(packages.map(\.isDefault) == [isDefault, false])
        for package in packages {
            #expect(package.kind.rawValue == kind)
            #expect(package.weightsDigest == "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        }
    }

    static let baseAndAdapterDefaultCases: [(Data, Int?)] = [
        (defaultsManifest([("b1", "base", "coreai", true), ("b2", "base", "coreai", true)]), nil),
        (defaultsManifest([("a1", "adapter", "coreai", true), ("a2", "adapter", "coreai", true),
                           ("a3", "adapter", "coreai", true), ("b1", "base", "coreai", true)]), 4),
        (defaultsManifest([("b1", "base", "coreai", true), ("b2", "base", "onnx", true)]), 2)
    ]

    @Test("Swift accepts one default base per port and every default adapter", arguments: baseAndAdapterDefaultCases)
    func manifestBaseAndAdapterDefaults(data: Data, acceptedCount: Int?) throws {
        if let acceptedCount {
            #expect(try ModelsManifest(data: data).packages.count == acceptedCount)
        } else {
            #expect(throws: ModelInstallError("models manifest names more than one default base for this port, which takes coreai")) {
                try ModelsManifest(data: data)
            }
        }
    }

    @Test("Defaults order finder, extractor, judge, base, then adapters in manifest order")
    func defaultEntriesInKindOrder() throws {
        let manifest = try ModelsManifest(data: Self.defaultsManifest([
            ("a1", "adapter", "coreai", true), ("judge", "judge", "coreai", true),
            ("base", "base", "coreai", true), ("finder", "finder", "coreai", true),
            ("other", "adapter", "coreai", false), ("a2", "adapter", "coreai", true),
            ("extractor", "extractor", "coreai", true)
        ]))
        #expect(ModelPackageInstaller.defaultEntries(manifest).map(\.id) == ["finder", "extractor", "judge", "base", "a1", "a2"])
    }

    @Test("Two default coreai judges are refused")
    func manifestRefusesCoreaiDefaultsForTheSameKind() {
        let data = Self.defaultsManifest([("judge-a", "judge", "coreai", true), ("judge-b", "judge", "coreai", true)])
        #expect(throws: ModelInstallError("models manifest names more than one default judge for this port, which takes coreai")) {
            try ModelsManifest(data: data)
        }
    }

    // Rust role twin: manifest_accepts_multiple_coreai_defaults_for_the_same_kind.
    @Test("Two default onnx judges are accepted by Swift")
    func manifestAcceptsMultipleOnnxDefaultsForTheSameKind() {
        let data = Self.defaultsManifest([("judge-a", "judge", "onnx", true), ("judge-b", "judge", "onnx", true)])
        #expect(throws: Never.self) {
            let manifest = try ModelsManifest(data: data)
            #expect(manifest.packages.count == 2)
        }
    }

    // Rust role twin: manifest_accepts_multiple_coreai_defaults_for_the_same_kind.
    @Test("Default onnx and candle judges are accepted by Swift")
    func manifestAcceptsOnnxAndCandleDefaultsForTheSameKind() throws {
        let data = Self.defaultsManifest([("judge-a", "judge", "onnx", true), ("judge-b", "judge", "candle", true)])
        #expect(try ModelsManifest(data: data).packages.count == 2)
    }

    @Test("Default coreai and onnx judges are accepted by Swift")
    func manifestAcceptsCoreaiAndOnnxDefaultsForTheSameKind() throws {
        let data = Self.defaultsManifest([("judge-a", "judge", "coreai", true), ("judge-b", "judge", "onnx", true)])
        #expect(try ModelsManifest(data: data).packages.count == 2)
    }

    @Test("One default coreai package per kind is accepted")
    func manifestAcceptsPortDefaultsForDifferentKinds() throws {
        let data = Self.defaultsManifest([
            ("finder", "finder", "coreai", true), ("extractor", "extractor", "coreai", true),
            ("judge", "judge", "coreai", true)])
        #expect(try ModelsManifest(data: data).packages.count == 3)
    }

    @Test("A default and non-default coreai judge are accepted")
    func manifestAcceptsADefaultAndNondefaultForTheSameKind() throws {
        let data = Self.defaultsManifest([("judge-a", "judge", "coreai", true), ("judge-b", "judge", "coreai", false)])
        #expect(try ModelsManifest(data: data).packages.count == 2)
    }

    @Test("The first broken kind in kind order is named")
    func manifestReportsTheFirstBrokenKindInKindsOrder() {
        let data = Self.defaultsManifest([
            ("judge-a", "judge", "coreai", true), ("judge-b", "judge", "coreai", true),
            ("extractor-a", "extractor", "coreai", true), ("extractor-b", "extractor", "coreai", true)])
        #expect(throws: ModelInstallError("models manifest names more than one default extractor for this port, which takes coreai")) {
            try ModelsManifest(data: data)
        }
    }

    @Test("An unknown runtime refusal names all three runtimes")
    func manifestRefusesAnUnknownRuntimeNamingAllThree() {
        #expect(throws: ModelInstallError("models manifest entry p: runtime is not coreai, candle or onnx")) {
            try ModelsManifest(data: Self.runtimeManifest("gliclass"))
        }
    }

    @Test("Swift skips a default onnx package without fetching")
    func swiftSkipsAnOnnxPackage() async throws {
        actor FetchCalls {
            var count = 0
            func record() { count += 1 }
        }
        let manifest = try ModelsManifest(data: Self.runtimeManifest("onnx"))
        let calls = FetchCalls()
        let installer = ModelPackageInstaller(
            settingsDirectory: URL(fileURLWithPath: "/unused"), runtime: "coreai",
            validate: { _, _, _ in nil }, keys: { _, _ in [:] },
            fetch: { _, _, _ in await calls.record() }, clearCompiledCache: { _ in })
        let outcomes = await installer.installDefaults(manifest)
        #expect(outcomes == [.skipped(id: "p", reason: "the package is for the onnx runtime; this port installs coreai")])
        #expect(await calls.count == 0)
    }

    @Test("The archive cap saturates at Int64.max, as in Rust")
    func archiveCapSaturates() throws {
        func entry(_ files: [InstalledModelPackage.File]) -> ModelsManifest.Entry {
            ModelsManifest.Entry(id: "p", kind: .extractor, shape: nil, runtime: "coreai", url: URL(string: "https://example.test/p")!,
                sha256: String(repeating: "0", count: 64), weightsID: Self.weights, files: files, isDefault: false)
        }
        let huge = InstalledModelPackage.File(path: "a", sha256: String(repeating: "0", count: 64), bytes: .max)
        #expect(entry([huge, huge, huge]).maximumArchiveBytes == .max)
        #expect(entry([.init(path: "a", sha256: String(repeating: "0", count: 64), bytes: 3200)]).maximumArchiveBytes
                == 3200 + 100 + 2048 + (1 << 20))
    }

    @Test("The download stops past its cap, and a redirect off https is refused before it is followed")
    func cappedDownloadDelegate() async throws {
        let session = URLSession(configuration: .ephemeral)
        defer { session.invalidateAndCancel() }
        let capped = CappedDownload(destination: URL(fileURLWithPath: "/nonexistent"), cap: 100)
        let task = session.downloadTask(with: URL(string: "https://example.invalid/p")!)
        capped.urlSession(session, downloadTask: task, didWriteData: 50, totalBytesWritten: 50, totalBytesExpectedToWrite: -1)
        #expect(capped.failureReason == nil)
        capped.urlSession(session, downloadTask: task, didWriteData: 51, totalBytesWritten: 101, totalBytesExpectedToWrite: -1)
        #expect(capped.failureReason == "the transfer passed its cap of 100 bytes")
        let stated = CappedDownload(destination: URL(fileURLWithPath: "/nonexistent"), cap: 100)
        stated.urlSession(session, downloadTask: task, didWriteData: 1, totalBytesWritten: 1, totalBytesExpectedToWrite: 101)
        #expect(stated.failureReason == "the transfer passed its cap of 100 bytes")
        let redirected = CappedDownload(destination: URL(fileURLWithPath: "/nonexistent"), cap: 100)
        let response = HTTPURLResponse(url: URL(string: "https://example.invalid/p")!, statusCode: 302, httpVersion: nil, headerFields: nil)!
        final class Followed: @unchecked Sendable { var request: URLRequest?? = .none }
        let refused = Followed()
        redirected.urlSession(session, task: task, willPerformHTTPRedirection: response,
                              newRequest: URLRequest(url: URL(string: "http://example.invalid/p")!)) { refused.request = .some($0) }
        #expect(refused.request == .some(nil))
        #expect(redirected.failureReason == "a redirect to http://example.invalid/p is not https")
        let allowed = CappedDownload(destination: URL(fileURLWithPath: "/nonexistent"), cap: 100)
        let followed = Followed()
        allowed.urlSession(session, task: task, willPerformHTTPRedirection: response,
                           newRequest: URLRequest(url: URL(string: "https://example.invalid/q")!)) { followed.request = .some($0) }
        #expect(followed.request??.url?.absoluteString == "https://example.invalid/q")
        #expect(allowed.failureReason == nil)
    }

    @Test("models install takes one package id, or --defaults")
    func argumentRules() throws {
        #expect(try ModelsInstallCommand.parse(["kgf-tiny"]).id == "kgf-tiny")
        let defaults = try ModelsInstallCommand.parse(["--defaults", "--manifest", "/m.json", "--db", "/e/x"])
        #expect(defaults.defaults && defaults.manifest == "/m.json" && defaults.db == "/e/x")
        for bad in [[], ["a", "--defaults"], ["a", "b"], ["--bogus"]] as [[String]] {
            #expect(throws: (any Error).self, "\(bad)") { _ = try ModelsInstallCommand.parse(bad) }
        }
        do { _ = try ModelsInstallCommand.parse([]); Issue.record("no id and no --defaults must be refused") }
        catch { #expect(ModelsInstallCommand.message(for: error) == "'models install' takes one package id, or --defaults.") }
    }
}
#endif
