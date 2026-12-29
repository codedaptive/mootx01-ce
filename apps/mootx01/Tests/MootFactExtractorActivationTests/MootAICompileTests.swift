#if os(macOS) && canImport(CoreAI)
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import Testing
@testable import MootAIProgram
import MootFactExtractorActivation

@Suite("mootai compile")
struct MootAICompileTests {
    @Test("compile's arguments: packages, units in order once, selector; an unknown unit or no package refused",
          arguments: [
              (["/m/a"], ["/m/a"], ["neural-engine", "gpu", "cpu"], nil),
              (["/m/a", "--unit", "cpu", "--unit", "neural-engine", "--unit", "cpu"], ["/m/a"], ["cpu", "neural-engine"], nil),
              (["/m/a", "/m/b", "--unit", "gpu", "--selector", "/m/f"], ["/m/a", "/m/b"], ["gpu"], "/m/f"),
              (["--unit", "tpu", "/m/a"], nil, nil, nil),
              (["--unit", "cpu"], nil, nil, nil),
          ] as [([String], [String]?, [String]?, String?)])
    func compileArguments(arguments: [String], packages: [String]?, units: [String]?, selector: String?) throws {
        guard let packages, let units else {
            #expect(throws: (any Error).self) { try MootAICommand.Compile.parse(arguments) }
            return
        }
        let command = try MootAICommand.Compile.parse(arguments)
        #expect(command.packages == packages)
        #expect(command.units.map(\.rawValue) == units)
        #expect(command.selector == selector)
    }

    @Test("A unit's compile prints its outcome line", arguments: [
        (ModelUnitCompile(model: "kgf-m", unit: .neuralEngine, outcome: .compiled), "kgf-m on neural-engine: compiled"),
        (ModelUnitCompile(model: "kgf-m", unit: .gpu, outcome: .alreadyCompiled), "kgf-m on gpu: already compiled"),
        (ModelUnitCompile(model: "kgf-m", unit: .cpu, outcome: .nothingToCompile), "kgf-m on cpu: nothing to compile"),
        (ModelUnitCompile(model: "kgf-m", unit: .gpu, outcome: .failed("not hosted")), "kgf-m on gpu: failed, not hosted"),
        (ModelUnitCompile(model: "kgf-m", unit: .gpu, outcome: .barredByEngineRefusal), "kgf-m on gpu: barred by an engine refusal"),
    ])
    func unitLine(compile: ModelUnitCompile, line: String) {
        #expect(MootAICompileLine.line(compile) == line)
    }

    @Test("Asked units on the ladder compile and the rest are off it, each in the asked order", arguments: [
        ([.neuralEngine, .gpu, .cpu], [.gpu, .cpu], [.gpu, .cpu], [.neuralEngine]),
        ([.cpu], [.gpu, .cpu], [.cpu], []),
        ([.neuralEngine], [.gpu, .cpu], [], [.neuralEngine]),
        ([.cpu, .neuralEngine, .gpu], [.neuralEngine, .gpu, .cpu], [.cpu, .neuralEngine, .gpu], []),
    ] as [([ModelComputeUnit], [ModelComputeUnit], [ModelComputeUnit], [ModelComputeUnit])])
    func onLadder(units: [ModelComputeUnit], ladder: [ModelComputeUnit], compile: [ModelComputeUnit],
                  off: [ModelComputeUnit]) {
        let split = MootAICommand.Compile.onLadder(units, ladder: ladder)
        #expect(split.compile == compile)
        #expect(split.off == off)
    }

    @Test("Every mootai process's loaders host the Tiny extractor package")
    func loadersHostTheTiny() {
        let tiny = ModelPackageDescriptor(packageID: "tiny", checkpointRevision: "r", assets: [], tokenizerHash: "",
            architecture: CoreAITinyPackage.architecture, precision: "q4", backendABI: CoreAITinyPackage.backendABI,
            adapterVersion: "", supportedTaskKinds: [], languages: [], inputLimit: 0, outputLimit: 0,
            installedBytes: 0, estimatedPeakBytes: 0)
        let loaders = MootAICommand.loaders(extractor: nil, spanEncoder: nil, pairScorer: nil)
        #expect(loaders.backendLoader(for: tiny) != nil)
    }

    @Test("An identity refusal is reported for each requested unit")
    func compileIdentityRefusal() async {
        let tiny = ModelPackageDescriptor(packageID: "tiny", checkpointRevision: "r", assets: [], tokenizerHash: "",
            architecture: CoreAITinyPackage.architecture, precision: "q4", backendABI: CoreAITinyPackage.backendABI,
            adapterVersion: "", supportedTaskKinds: [], languages: [], inputLimit: 0, outputLimit: 0,
            installedBytes: 0, estimatedPeakBytes: 0)
        let outcomes = await ModelCompileAhead.compile(tiny,
            loaders: MootAICommand.loaders(extractor: nil, spanEncoder: nil, pairScorer: nil),
            units: [.gpu, .cpu], judgeTemplateSHA256: nil, announce: { _, _ in })
        #expect(outcomes.map { MootAICompileLine.line($0) }
            == ["tiny on gpu: failed, unsupportedPackage", "tiny on cpu: failed, unsupportedPackage"])
    }

    @Test("A required encoder's compile loaders host it alone, under its model name", arguments: [
        (RequiredEncoder.spanEncoder, ["arctic-embed-s-w60"], [String]()),
        (.pairScorer, [], ["ms-marco-minilm-l6-cross-v1"]),
    ])
    func encoderLoaders(encoder: RequiredEncoder, spanEncoders: [String], pairScorers: [String]) {
        let loaders = MootAICommand.Compile.encoderLoaders(encoder, directory: URL(fileURLWithPath: "/m/e", isDirectory: true))
        #expect(loaders.spanEncoders.keys.sorted() == spanEncoders)
        #expect(loaders.pairScorers.keys.sorted() == pairScorers)
    }

    @Test("The announce line names the model and the unit")
    func announceLine() {
        #expect(MootAICompileLine.announce(model: "kgf-m", unit: .neuralEngine) == "compiling kgf-m on neural-engine")
    }

    @Test("A package without descriptors fails each unit under its directory's leaf")
    func failedLines() {
        #expect(MootAICompileLine.failed(packageDirectory: URL(fileURLWithPath: "/models/kgf-judge", isDirectory: true),
                                         units: [.gpu, .cpu], reason: "no record")
            == ["kgf-judge on gpu: failed, no record", "kgf-judge on cpu: failed, no record"])
    }
}
#endif
