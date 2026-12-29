import Darwin
import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit

/// The judge through the model runtime, and the stage-ordered prefetch of the
/// selected extractor. Rust twins: `fact_judge_runtime` unit tests,
/// `selected_tiny_fact_extractor` prefetch test.
@Suite struct FactJudgeRuntimeTests {
    @Test("a judge scores through the runtime: charged, loaded, unloaded when idle and loaded again")
    func judgeThroughTheRuntime() async throws {
        let root = try FactJudgeStageVector.package([:])
        defer { try? FileManager.default.removeItem(at: root) }
        let package = try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest())
        let descriptor = try FactJudgeRuntime.descriptor(package: package)
        // The stub has no model: its charge is its installed bytes, every file an asset.
        #expect(descriptor.estimatedPeakBytes == descriptor.installedBytes)
        #expect(Set(descriptor.assets.map(\.name)) == Set((Array(package.filesSHA256.keys) + [FactJudgePackage.manifestName]).map { "judge/" + $0 }))
        #expect(descriptor.backendABI == FactJudgeRuntime.backendABI)
        let registry = FactJudgeBackendRegistry()
        registry.register(package, for: descriptor.packageID)
        let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .inline, factory: JudgeFactory(registry: registry))
        let judge = RuntimeFactJudge(descriptor: descriptor, manager: manager)
        for span in FactJudgeStageVector.spans() {
            for template in span.templates {
                let candidate = FactJudgeCandidate(template: template, variant: nil, fields: [:])
                let direct = try await package.judge.judge(candidate, spanText: span.text, source: .localOnly)
                #expect(try await judge.judge(candidate, spanText: span.text, source: .localOnly) == direct)
            }
        }
        #expect(await manager.status(now: Date()).loadedPackages.contains(descriptor.packageID))
        await manager.releaseIdle(now: Date().addingTimeInterval(3_600))
        #expect(!(await manager.status(now: Date()).loadedPackages.contains(descriptor.packageID)))
        let span = FactJudgeStageVector.spans()[0]
        let candidate = FactJudgeCandidate(template: span.templates[0], variant: nil, fields: [:])
        #expect(try await judge.judge(candidate, spanText: span.text, source: .localOnly) == (try await package.judge.judge(candidate, spanText: span.text, source: .localOnly)))
        // Released at once when idle, and loaded again by the next score.
        await judge.releaseModel()
        #expect(!(await manager.status(now: Date()).loadedPackages.contains(descriptor.packageID)))
        #expect(!(await manager.unloadIfIdle(packageID: descriptor.packageID)), "nothing loaded: nothing to unload")
        #expect(try await judge.judge(candidate, spanText: span.text, source: .localOnly) == (try await package.judge.judge(candidate, spanText: span.text, source: .localOnly)))
        // Unknown to the registry: unsupportedPackage is an inference failure, not temporary unavailability.
        let stranger = RuntimeFactJudge(descriptor: descriptor, manager: ModelRuntimeManager(limitBytes: 1 << 30,
            hostPolicy: .inline, factory: JudgeFactory(registry: FactJudgeBackendRegistry())))
        await #expect(throws: FactExtractionError.inferenceFailed("judge model: unsupportedPackage")) {
            _ = try await stranger.score(candidate, spanText: span.text)
        }
        // No memory for the judge: the score is unavailable (the source waits), never inferenceFailed.
        let small = RuntimeFactJudge(descriptor: descriptor, manager: ModelRuntimeManager(limitBytes: 1,
            hostPolicy: .inline, factory: JudgeFactory(registry: registry)))
        await #expect(throws: FactExtractionError.unavailable("judge model: resourceDenied")) {
            _ = try await small.score(candidate, spanText: span.text)
        }
    }

    struct RefusingFactory: ModelRuntimeBackendFactory {
        let failure: RuntimeFailure
        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend { throw failure }
    }

    @Test("judge load failures retain their runtime category", arguments: [
        RuntimeFailure.assetMismatch, .unsupportedPackage, .inferenceFailed, .unavailableBackend
    ])
    func judgeLoadFailureRetainsCategory(_ failure: RuntimeFailure) async throws {
        let root = try FactJudgeStageVector.package([:])
        defer { try? FileManager.default.removeItem(at: root) }
        let package = try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest())
        let descriptor = try FactJudgeRuntime.descriptor(package: package)
        let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .inline,
            factory: RefusingFactory(failure: failure))
        let judge = RuntimeFactJudge(descriptor: descriptor, manager: manager)
        let span = FactJudgeStageVector.spans()[0]
        let candidate = FactJudgeCandidate(template: span.templates[0], variant: nil, fields: [:])
        let expected: FactExtractionError = failure == .unavailableBackend
            ? .unavailable("judge model: \(failure)")
            : .inferenceFailed("judge model: \(failure)")
        await #expect(throws: expected) { _ = try await judge.score(candidate, spanText: span.text) }
        await #expect(throws: expected) {
            _ = try await judge.judge(candidate, spanText: span.text, source: .localOnly)
        }
    }

    /// Records each model call in order.
    actor Log { var calls: [String] = []; func add(_ call: String) { calls.append(call) } }
    struct LoggingSelector: FactSpanListSelector {
        let inner: FactJudgeStageConformanceTests.Selector; let log: Log
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            try await inner.split(text: text, maximumContentTokens: maximumContentTokens)
        }
        func find(text: String) async throws -> [FactTemplateFinding] { await log.add("find"); return try await inner.find(text: text) }
    }
    struct LoggingJudge: FactJudge {
        let inner: any FactJudge; let log: Log
        func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
            await log.add("judge"); return try await inner.judge(candidate, spanText: spanText, source: source)
        }
        func releaseModel() async { await log.add("release") }
    }

    @Test("a prefetch runs every finder, then every Tiny entry, then every judge score, and the extraction reads them")
    func prefetchRunsStageByStage() async throws {
        let root = try FactJudgeStageVector.package([:])
        defer { try? FileManager.default.removeItem(at: root) }
        let stub = try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest()).judge
        let library = try FactJudgeStageConformanceTests.library()
        let spans = FactJudgeStageVector.spans()
        let log = Log()
        let generator = try FactJudgeStageConformanceTests.extractor(judge: nil)
        let reference = try await FactJudgeStageConformanceTests.extractor(judge: stub)
            .extractShaped(FactJudgeStageConformanceTests.request())
        let extractor = SelectedTinyFactExtractor(spec: generator.spec, library: library,
            selector: LoggingSelector(inner: .init(spans: spans, templates: library.templates.keys.sorted()), log: log),
            judge: LoggingJudge(inner: stub, log: log)) { prompt, budget in
                await log.add("generate")
                // The vector's Tiny answer for the prompt's span and template, as the shared extractor gives it.
                let span = spans.first { prompt.hasPrefix("<|input|>\n### Text:\n" + $0.text + "\n\n### Template:\n") }!
                let outputs = try JSONSerialization.jsonObject(with: Data(span.raw.utf8)) as! [String: Any]
                let key = outputs.keys.first { prompt.contains("\n    \"" + $0 + "\": [\n") }!
                return String(decoding: try JSONSerialization.data(withJSONObject: [key: outputs[key]!]), as: UTF8.self)
            }
        let request = FactJudgeStageConformanceTests.request()
        await extractor.prefetch([request])
        let prefetched = await log.calls
        #expect(prefetched.contains("judge"))
        let order = ["find", "generate", "judge"]
        #expect(prefetched == prefetched.sorted { order.firstIndex(of: $0)! < order.firstIndex(of: $1)! },
                "every finder before every generation before every score: \(prefetched)")
        let result = try await extractor.extractShaped(request)
        #expect(await log.calls == prefetched, "the extraction reads the prefetch and calls no model")
        #expect(result.response.candidates.map(\.confidence) == reference.response.candidates.map(\.confidence))
        #expect(result.canonicalCandidates.map(\.canonicalValue) == reference.canonicalCandidates.map(\.canonicalValue))
        #expect(result.rejectedReasons == reference.rejectedReasons)
        await extractor.endPrefetch()
        #expect(await log.calls == prefetched + ["release"], "the judge lets go of its model once the batch is done")
        _ = try await extractor.extractShaped(request)
        #expect(await log.calls.count == prefetched.count * 2 + 1, "after the prefetch ends every stage runs again")
    }

    @Test("a cancelled batch's prefetch calls no model and keeps nothing")
    func cancelledPrefetchCallsNoModel() async throws {
        let root = try FactJudgeStageVector.package([:])
        defer { try? FileManager.default.removeItem(at: root) }
        let stub = try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest()).judge
        let library = try FactJudgeStageConformanceTests.library()
        let spans = FactJudgeStageVector.spans()
        let log = Log()
        let generator = try FactJudgeStageConformanceTests.extractor(judge: nil)
        let extractor = SelectedTinyFactExtractor(spec: generator.spec, library: library,
            selector: LoggingSelector(inner: .init(spans: spans, templates: library.templates.keys.sorted()), log: log),
            judge: LoggingJudge(inner: stub, log: log)) { _, _ in
                await log.add("generate")
                return "{}"
            }
        let request = FactJudgeStageConformanceTests.request()
        // The task cancels itself before the prefetch starts, as a batch
        // cancelled between its discard retry and its per-source loop.
        await Task {
            withUnsafeCurrentTask { $0?.cancel() }
            await extractor.prefetch([request])
        }.value
        let prefetched = await log.calls
        #expect(prefetched.isEmpty, "a cancelled prefetch calls no model: \(prefetched)")
        // Its result does not matter here, only that it reached the finders.
        _ = try? await extractor.extractShaped(request)
        #expect(await log.calls.contains("find"), "nothing was kept, so the extraction calls the models itself")
        await extractor.endPrefetch()
    }

    // Rust twin: `fact_judge_runtime::tests::the_registry_keeps_each_judges_template_digest`.
    @Test("the registry keeps each judge's template digest")
    func registryKeepsEachJudgesTemplateDigest() throws {
        // A stub judge whose manifest pins the template digest "t", registered under its descriptor's package id.
        let first = try FactJudgeStageVector.package(["manifest": ["template_sha256": "t"] as [String: Any]])
        defer { try? FileManager.default.removeItem(at: first) }
        let firstPackage = try FactJudgePackage(directory: first, templateSHA256: "t")
        let descriptor = try FactJudgeRuntime.descriptor(package: firstPackage)
        let registry = FactJudgeBackendRegistry()
        registry.register(firstPackage, for: descriptor.packageID)
        #expect(registry.judgeTemplateSHA256(for: descriptor) == "t")
        // The same descriptor under a package id nothing registered: no digest.
        let unregistered = ModelPackageDescriptor(packageID: "unregistered", checkpointRevision: descriptor.checkpointRevision,
            assets: descriptor.assets, tokenizerHash: descriptor.tokenizerHash, architecture: descriptor.architecture,
            precision: descriptor.precision, backendABI: descriptor.backendABI, adapterVersion: descriptor.adapterVersion,
            supportedTaskKinds: descriptor.supportedTaskKinds, languages: descriptor.languages,
            inputLimit: descriptor.inputLimit, outputLimit: descriptor.outputLimit,
            installedBytes: descriptor.installedBytes, estimatedPeakBytes: descriptor.estimatedPeakBytes)
        #expect(registry.judgeTemplateSHA256(for: unregistered) == nil)
        // A later activation's package under the same package id replaces the earlier one's digest.
        let second = try FactJudgeStageVector.package(["manifest": ["template_sha256": "u"] as [String: Any]])
        defer { try? FileManager.default.removeItem(at: second) }
        let secondPackage = try FactJudgePackage(directory: second, templateSHA256: "u")
        registry.register(secondPackage, for: descriptor.packageID)
        #expect(registry.judgeTemplateSHA256(for: descriptor) == "u")
    }

    // Rust twin of the log rows: fact_judge_runtime::tests::descriptor_logs_one_line_when_a_model_judges_peak_is_below_installed.
    @Test("a model judge is charged its receipt's peak, or its installed bytes with one log line when the peak is below them", arguments: [
            ("no receipt", nil, .success(nil)),
            ("no peak", #"{"schema_version":1}"#, .success(nil)),
            ("peak above installed", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, .success(1_000_000_000)),
            ("peak below installed", #"{"schema_version":1,"measured_peak_bytes":1}"#, .success(nil)),
            ("does not parse", "not json", .success(nil)),
            ("other schema", #"{"schema_version":2,"measured_peak_bytes":1000000000}"#, .success(nil)),
            ("symlinked", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, .failure(.unsupportedPackage)),
            ("oversized", String(repeating: " ", count: ModelReceiptFile.maximumBytes + 1), .failure(.unsupportedPackage)),
            ("pin differs", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, .failure(.assetMismatch)),
            ("unreadable", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, .success(nil)),
            ("directory at path", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, .failure(.unsupportedPackage)),
            ("fifo at path", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, .failure(.unsupportedPackage)),
            ("dangling receipt link", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, .failure(.unsupportedPackage)),
            ("dangling model link", nil, .failure(.unsupportedPackage)),
            ("unpinned with a peak", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, .success(1_000_000_000)),
            ("unpinned unparsable", "not json", .success(nil)),
        ] as [(String, String?, Result<Int64?, RuntimeFailure>)])
    func aModelJudgeIsChargedItsReceiptPeakOrItsInstalledBytes(
        _ name: String, receipt: String?, expected: Result<Int64?, RuntimeFailure>
    ) throws {
            let pinned = !name.hasPrefix("unpinned")
            let extras = pinned ? receipt.map { ["export-receipt.json": $0] } ?? [:] : [:]
            let root = try CrossEncoderJudgeV2Package.writePackage(CrossEncoderJudgeV2Package.fp16Manifest(pinning: extras), extraFiles: extras)
            defer { try? FileManager.default.removeItem(at: root) }
            let package = try FactJudgePackage(directory: root, templateSHA256: CrossEncoderJudgeV2Package.digest)
            let receiptURL = root.appendingPathComponent("export-receipt.json")
            defer {
                if name == "unreadable" {
                    try? FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: receiptURL.path)
                }
            }
            switch name {
            case "unreadable":
                try FileManager.default.setAttributes([.posixPermissions: 0], ofItemAtPath: receiptURL.path)
            case "directory at path":
                try FileManager.default.removeItem(at: receiptURL)
                try FileManager.default.createDirectory(at: receiptURL, withIntermediateDirectories: false)
            case "fifo at path":
                try FileManager.default.removeItem(at: receiptURL)
                #expect(mkfifo(receiptURL.path, 0o644) == 0)
            case "dangling receipt link":
                try FileManager.default.removeItem(at: receiptURL)
                try FileManager.default.createSymbolicLink(at: receiptURL, withDestinationURL: root.appendingPathComponent("missing"))
            case "dangling model link":
                let modelURL = root.appendingPathComponent("model.aimodel/main.mlirb")
                try FileManager.default.removeItem(at: modelURL)
                try FileManager.default.createSymbolicLink(at: modelURL, withDestinationURL: root.appendingPathComponent("missing"))
            case "unpinned with a peak", "unpinned unparsable":
                try Data(try #require(receipt).utf8).write(to: receiptURL)
            case "symlinked":
                let target = root.appendingPathComponent("receipt-target.json")
                try FileManager.default.moveItem(at: receiptURL, to: target)
                try FileManager.default.createSymbolicLink(at: receiptURL, withDestinationURL: target)
            case "pin differs":
                try Data("{}".utf8).write(to: receiptURL)
            default:
                break
            }
            let got: Result<Int64?, RuntimeFailure>
            do {
                var logged: [String] = []
                let descriptor = try FactJudgeRuntime.descriptor(package: package) { logged.append($0) }
                got = .success(descriptor.estimatedPeakBytes == descriptor.installedBytes ? nil : descriptor.estimatedPeakBytes)
                let lines = name == "peak below installed"
                    ? ["FactExtractionKit: judge \(root.lastPathComponent) export receipt measured_peak_bytes 1 is below installed \(descriptor.installedBytes); charging installed"]
                    : []
                #expect(logged == lines, "\(name)")
            } catch let failure as RuntimeFailure { got = .failure(failure) }
            #expect(got == expected, "\(name)")
    }

    @Test("a judge that pins an absent receipt loads without it; a changed receipt or another missing file is refused",
          arguments: [
              ("absent receipt", [:], [:], nil, nil, nil),
              ("receipt bytes differ", [:], ["export-receipt.json": "{}"], nil,
               .invalidRequest("judge package file hash differs"), nil),
              ("other pinned file missing", ["other.bin": "x"], [:], nil,
               .invalidRequest("judge package file set differs"), nil),
              ("oversized receipt in place of its pin", [:],
               ["export-receipt.json": String(repeating: " ", count: ModelReceiptFile.maximumBytes + 1)], nil,
               nil, .unsupportedPackage),
              ("receipt of exactly the maximum in place of its pin", [:],
               ["export-receipt.json": String(repeating: " ", count: ModelReceiptFile.maximumBytes)], nil,
               .invalidRequest("judge package file hash differs"), nil),
              ("receipt of exactly the maximum matching its pin", [:],
               ["export-receipt.json": String(repeating: " ", count: ModelReceiptFile.maximumBytes)],
               String(repeating: " ", count: ModelReceiptFile.maximumBytes), nil, nil),
          ] as [(String, [String: String], [String: String], String?, FactExtractionError?, RuntimeFailure?)])
    func aJudgeThatPinsAnAbsentReceiptLoadsWithoutIt(_ name: String, otherPins: [String: String],
                                                     written: [String: String], pinnedReceipt: String?,
                                                     initFailure: FactExtractionError?,
                                                     descriptorFailure: RuntimeFailure?) throws {
        let pins = otherPins.merging(["export-receipt.json": pinnedReceipt ?? #"{"schema_version":1,"measured_peak_bytes":1000000000}"#]) { a, _ in a }
        let root = try CrossEncoderJudgeV2Package.writePackage(CrossEncoderJudgeV2Package.fp16Manifest(pinning: pins),
                                                             extraFiles: written)
        defer { try? FileManager.default.removeItem(at: root) }
        if let initFailure {
            #expect(throws: initFailure, "\(name)") {
                try FactJudgePackage(directory: root, templateSHA256: CrossEncoderJudgeV2Package.digest)
            }
            return
        }
        let package: FactJudgePackage
        do {
            package = try FactJudgePackage(directory: root, templateSHA256: CrossEncoderJudgeV2Package.digest)
        } catch {
            Issue.record("\(name): package initialization unexpectedly failed: \(error)")
            return
        }
        if let descriptorFailure {
            #expect(throws: descriptorFailure, "\(name)") {
                try FactJudgeRuntime.descriptor(package: package)
            }
            return
        }
        let descriptor = try FactJudgeRuntime.descriptor(package: package)
        #expect(descriptor.estimatedPeakBytes == descriptor.installedBytes)
        #expect(descriptor.assets.contains { $0.name == "judge/export-receipt.json" } == (written["export-receipt.json"] != nil))
    }
}
