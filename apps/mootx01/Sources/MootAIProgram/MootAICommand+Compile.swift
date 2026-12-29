#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import Foundation
import ModelRuntimeKit
import MootFactExtractorActivation

extension MootAICommand {
    public struct Compile: AsyncParsableCommand {
        public static let configuration = CommandConfiguration(
            commandName: "compile",
            abstract: "Compile installed model packages ahead of use; one line per unit, exit 0 whatever the outcomes.")

        @Argument(help: "An installed finder, judge or extractor package directory, or the required span encoder (arctic-embed-s-w60) or pair scorer (ms-marco-minilm-l6-cross-v1) directory (one or more).")
        var packages: [String] = []

        @Option(name: .customLong("unit"), help: "neural-engine, gpu or cpu (repeatable; default all three).",
                transform: { raw in
                    guard let unit = ModelComputeUnit(rawValue: raw) else {
                        throw ValidationError("--unit is neural-engine, gpu or cpu")
                    }
                    return unit
                })
        var givenUnits: [ModelComputeUnit] = []

        @Option(name: .customLong("selector"), help: "The installed finder package directory a judge compiles against.")
        var selector: String?

        @Option(name: .customLong("coreai-precision"))
        var coreAIPrecision: String?

        public init() {}

        var units: [ModelComputeUnit] {
            guard !givenUnits.isEmpty else { return ModelComputeUnit.allCases }
            return givenUnits.reduce(into: []) { kept, unit in if !kept.contains(unit) { kept.append(unit) } }
        }

        public func validate() throws {
            guard !packages.isEmpty else { throw ValidationError("compile takes at least one package directory") }
        }

        public mutating func run() async throws {
            MootAICommand.adoptEngineGuard()
            let loaders = MootAICommand.loaders(extractor: nil, spanEncoder: nil, pairScorer: nil)
            let selectorDirectory = selector.map { URL(fileURLWithPath: $0, isDirectory: true) }
            for path in packages {
                let directory = URL(fileURLWithPath: path, isDirectory: true)
                if let encoder = RequiredEncoder(name: directory.lastPathComponent) {
                    await Self.compileEncoder(encoder, directory: directory, units: units)
                    continue
                }
                let descriptors: [(descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?,
                                   units: [ModelComputeUnit])]
                do {
                    descriptors = try ProcessModelRuntime.compileDescriptors(packageDirectory: directory,
                                                                             selectorDirectory: selectorDirectory,
                                                                             coreAIPrecision: coreAIPrecision)
                } catch {
                    MootAICompileLine.failed(packageDirectory: directory, units: units,
                                             reason: ProcessModelRuntime.refusalReason(error)).forEach(Self.emit)
                    continue
                }
                for (descriptor, digest, ladder) in descriptors {
                    let split = Self.onLadder(units, ladder: ladder)
                    let compiles = await ModelCompileAhead.compile(descriptor, loaders: loaders, units: split.compile,
                                                                   judgeTemplateSHA256: digest,
                                                                   announce: { model, unit in
                                                                       Self.emit(MootAICompileLine.announce(model: model, unit: unit))
                                                                   })
                    let outcomes = compiles + split.off.map {
                        ModelUnitCompile(model: descriptor.packageID, unit: $0, outcome: .nothingToCompile)
                    }
                    units.compactMap { unit in outcomes.first { $0.unit == unit } }
                        .map(MootAICompileLine.line).forEach(Self.emit)
                }
            }
        }

        static func onLadder(_ units: [ModelComputeUnit], ladder: [ModelComputeUnit])
            -> (compile: [ModelComputeUnit], off: [ModelComputeUnit]) {
            (units.filter(ladder.contains), units.filter { !ladder.contains($0) })
        }

        static func emit(_ line: String) {
            print(line)
            fflush(stdout)
        }
    }
}
#endif
