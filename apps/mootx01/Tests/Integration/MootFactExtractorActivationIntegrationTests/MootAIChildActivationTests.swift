// One suite's tests (163 lines): the test rule keeps one suite under 300 lines in one file.
#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
@testable import FactExtractionKitProviders
import CorpusKitProviders
import Darwin
import Foundation
import ModelRuntimeKit
import MootProductIdentity
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

/// Loads the reference judge in this process for comparison with the child.
private struct InProcessFactory: ModelRuntimeBackendFactory {
    let judge: FactJudgePackage
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        FactJudgeRuntimeBackend(judge: try judge.freshJudge())
    }
}

/// The finder fixture with placeholder Tiny assets, activated through
/// `ProcessModelRuntime.extractor` (which registers the judge it validates).
private func activatedWithTheProduct(judge: URL? = nil) throws
    -> (selector: URL, extractor: SelectedTinyFactExtractor) {
    let selector = try FinderPackageFixture.make()
    do {
        let tiny = selector.appendingPathComponent("tiny-q4.aimodel")
        try FileManager.default.createDirectory(at: tiny, withIntermediateDirectories: true)
        try Data("placeholder".utf8).write(to: tiny.appendingPathComponent("weights.bin"))
        try Data(#"{"schema_version":1,"precision":"q4","prefill_tokens":1024,"measured_peak_bytes":1095761920}"#.utf8)
            .write(to: selector.appendingPathComponent(NuExtractExportReceipt.fileName))
        let extractor = try #require(try ProcessModelRuntime.extractor(assetURL: tiny,
            tokenizerURL: selector.appendingPathComponent("tokenizer.json"), modelVersion: "test",
            selectorDirectory: selector, judgeDirectory: judge) as? SelectedTinyFactExtractor)
        return (selector, extractor)
    } catch {
        // The caller receives the selector only on success, so a throw removes it here.
        try? FileManager.default.removeItem(at: selector)
        throw error
    }
}

/// The judge runs in the process's `mootai` child (ModelRuntimeKit's
/// `MootAIChild`), and its child scores equal the in-process judge's. The
/// finder members, the standalone Arctic selector, the FDC classifier and
/// LLMLingua fp16 also run in the child; their tests assert the child's launch
/// and their typed errors.
///
/// The process's built `mootai serve` child counter and the built-mootai starters
/// run one at a time, so another test's child cannot disturb the count. The
/// script-backed and in-process cases run in their independent suite
/// (`MootAIChildFixtureActivationTests`).
@Suite("mootai child activation", .serialized)
struct MootAIChildActivationTests {

    /// The built `mootai` reads the judge package again from its directory, checks
    /// it is the descriptor the parent sent and scores it: the same confidences
    /// as in process, and one child for both.
    @Test("the built mootai scores a judge exactly as the in-process judge does")
    func childJudgeEqualsInProcessJudge() async throws {
        let selector = try FinderPackageFixture.make()
        defer { try? FileManager.default.removeItem(at: selector) }
        let template = try FactFinderPackage(directory: selector, runtime: "gliclass-coreai").templateSHA256
        let root = try stubJudge(templateSHA256: template)
        defer { try? FileManager.default.removeItem(at: root) }
        let package = try FactJudgePackage(directory: root, templateSHA256: template)
        let descriptor = try FactJudgeRuntime.descriptor(package: package)
        let child = try MootAIChild(executableURL: try productMootAI())
        let inChild = RuntimeFactJudge(descriptor: descriptor, manager: manager(ChildFactory(child: child, judgeTemplate: template)))
        let inProcess = RuntimeFactJudge(descriptor: descriptor, manager: manager(InProcessFactory(judge: package)))
        let span = "Ada Lovelace was 36 when she died."
        for candidate in [FactJudgeCandidate(template: "age", variant: nil, fields: ["age": "36"]),
                          FactJudgeCandidate(template: "age", variant: nil, fields: ["age": "37"])] {
            let scored = try await inChild.score(candidate, spanText: span)
            #expect(scored == (try await inProcess.score(candidate, spanText: span)))
        }
        #expect(try await inChild.score(FactJudgeCandidate(template: "age", variant: nil, fields: ["age": "36"]), spanText: span) == 0.875)
        #expect(await child.childLaunches() == 1)
        await inChild.releaseModel()
    }

    /// The product factory sends the judge to the process's `mootai` child: an
    /// extractor activated with the child installed from the built `mootx01`
    /// scores a stub judge through `ProcessModelRuntime.manager`, a `mootai serve`
    /// child of this process answers it, and the score is the table's. Its last
    /// package unloaded, the child ends.
    @Test("the product factory scores the judge in the mootai child")
    func productFactoryRoutesTheJudgeToTheChild() async throws {
        let settings = FileManager.default.temporaryDirectory.appendingPathComponent("mootai-settings-\(UUID().uuidString)")
        let child = try #require(ProcessModelRuntime.installMootAIChild(settingsDirectory: settings,
                                                                         executableURL: try productBinary()))
        // The judge's template is the fixture library's digest, the same for every fixture.
        let fixture = try FinderPackageFixture.make()
        defer { try? FileManager.default.removeItem(at: fixture) }
        let template = try FactFinderPackage(directory: fixture, runtime: "gliclass-coreai").templateSHA256
        let judgeRoot = try stubJudge(templateSHA256: template)
        defer { try? FileManager.default.removeItem(at: judgeRoot) }
        let (selector, extractor) = try activatedWithTheProduct(judge: judgeRoot)
        defer { try? FileManager.default.removeItem(at: selector) }
        let judge = try #require(extractor.judge as? RuntimeFactJudge)
        let score = try await judge.score(FactJudgeCandidate(template: "age", variant: nil, fields: ["age": "36"]),
                                          spanText: "Ada Lovelace was 36 when she died.")
        #expect(score == 0.875)
        #expect(await child.childLaunches() >= 1)
        #expect(!childProcesses(running: child.executableURL, subcommand: "serve").isEmpty)
        await judge.releaseModel()
        #expect(childProcesses(running: child.executableURL, subcommand: "serve").isEmpty)
    }

    /// The product factory loads a finder member in its `mootai` child: a member
    /// pass through a manager over the factory starts one child of the built
    /// `mootai`. The fixture's placeholder weights cannot load, so the pass fails
    /// with the finders' typed error, from the child.
    ///
    /// The fixture's tokenizer is empty, so the child's finder load fails with the typed
    /// `assetMismatch`. The manager passes that failure through, and
    /// `RuntimeFactFinders.probabilities` reports it as `finder member: assetMismatch`,
    /// the same text the Rust twin yields.
    @Test("the product factory loads a finder member in the mootai child")
    func productFactoryRoutesFinderMembersToTheChild() async throws {
        let (selector, _) = try activatedWithTheProduct()
        defer { try? FileManager.default.removeItem(at: selector) }
        let package = try FactFinderPackage(directory: selector, runtime: "gliclass-coreai")
        let descriptors = try memberDescriptors(package)
        let (slot, child) = try builtMootAISlot()
        let finders = try RuntimeFactFinders(package: package, descriptors: descriptors,
                                             manager: manager(productFactory(slot)))
        await #expect(throws: FactExtractionError.unavailable("finder member: assetMismatch")) {
            _ = try await finders.findPass(0, spans: ["Ada Lovelace was 36 when she died."])
        }
        #expect(await child.childLaunches() == 1)
        _ = await child.stopIfUnused()
    }

    @Test("the product factory loads the Arctic selector, the FDC classifier, LLMLingua fp16 and LLMLingua w8a16 in the mootai child")
    func productFactoryRoutesTheOtherCoreAILoads() async throws {
        let fm = FileManager.default
        let selector = try ArcticPackageFixture.make()
        defer { try? fm.removeItem(at: selector) }
        let root = fm.temporaryDirectory.appendingPathComponent("other-coreai-\(UUID().uuidString)")
        try fm.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let (fdc, fp16, w8a16) = try otherCoreAIDescriptors(in: root)
        let arctic = try ProcessModelRuntime.arcticSelectorDescriptor(directory: selector)
        for descriptor in [arctic, fdc, fp16, w8a16] {
            let (slot, child) = try builtMootAISlot()
            await #expect(throws: (any Error).self, "\(descriptor.architecture) \(descriptor.precision)") {
                _ = try await productFactory(slot).load(descriptor: descriptor)
            }
            #expect(await child.childLaunches() == 1, "\(descriptor.architecture) \(descriptor.precision)")
            _ = await child.stopIfUnused()
        }
    }

}
#endif
