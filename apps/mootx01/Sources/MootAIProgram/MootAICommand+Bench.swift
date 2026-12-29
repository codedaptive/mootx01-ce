#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CorpusKitProviders
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Synchronization

extension MootAICommand {
    /// `mootai bench`: a fixed workload on one model in this process
    /// (ModelRuntimeKit `ModelBench`), printed as one JSON object with the
    /// process's peak memory, a stack sample taken while the items ran, and,
    /// under `--stress`, a second process holding the Neural Engine.
    public struct Bench: AsyncParsableCommand {
        public static let configuration = CommandConfiguration(
            commandName: "bench", abstract: "Run a fixed workload on one model and print placement, timing and memory as JSON.")

        @Option(name: .customLong("model"),
                help: "encoder / pair: the model directory; classifier: a package descriptor JSON file; nuextract: unused.")
        var model: String = ""

        @Option(name: .customLong("kind"), help: "encoder, pair, classifier or nuextract.")
        var kind: String

        @Option(name: .customLong("inputs"),
                help: "One input per line: a text (encoder), query<TAB>passage (pair), a JSON request (classifier), a prompt (nuextract).")
        var inputs: String

        @Option(name: .customLong("repeat"), help: "Passes over the inputs after the first call.")
        var repeats: Int = 1

        @Flag(name: .customLong("stress"), help: "Hold the Neural Engine from a second process while the bench runs.")
        var stress = false

        /// The stress process: the same workload without output, pass after
        /// pass, until killed or until its parent has gone (a pass in flight
        /// finishes first).
        @Flag(name: .customLong("hold"), help: .hidden)
        var hold = false

        @Option(name: .customLong("gpu-first"), help: "A model to start GPU-first (repeatable).")
        var gpuFirst: [String] = []

        @Argument(parsing: .postTerminator, help: "After --, the Tiny extractor's options (nuextract).")
        var nuExtract: [String] = []

        public init() {}

        public mutating func run() async throws {
            MootAICommand.adoptEngineGuard()
            let lines = try String(contentsOfFile: inputs, encoding: .utf8).split(separator: "\n").map(String.init)
                .filter { !$0.isEmpty }
            guard !lines.isEmpty else { throw ValidationError("--inputs has no line") }
            // Every input is read before anything loads or a stress process starts.
            let parsed = try parse(lines)
            ModelHost.adoptProcessRules(gpuFirst: Set(gpuFirst))
            let host = try makeHost()
            let now: @Sendable () -> ContinuousClock.Instant = { ContinuousClock.now }
            if hold {
                // The stress process: the workload pass after pass on one host (the model stays loaded) until the
                // bench that started it kills it, or ends without doing so (this process is then reparented).
                let parent = getppid()
                while getppid() == parent {
                    let pass = await workload(host: host, parsed: parsed, repeats: 1, now: now, minimumSeconds: 0,
                                              afterLoad: {})
                    // A model that is waiting or off fails at once; pause rather than spin.
                    if pass.loadSeconds == nil { try await Task.sleep(for: .seconds(1)) }
                }
                return
            }
            let stressing = stress ? try MootAIBenchProcess.startStress() : nil
            defer { stressing?.terminate() }
            if stressing != nil { try await Task.sleep(for: .seconds(MootAIBenchProcess.stressHeadStart)) }
            let sampler = MootAIBenchProcess.Sampler()
            // The items run at least as long as the sample, so the sample sees them run.
            var report = await workload(host: host, parsed: parsed, repeats: repeats, now: now,
                                        minimumSeconds: MootAIBenchProcess.sampledItemSeconds,
                                        afterLoad: { sampler.start() })
            report.stackSample = sampler.finish()
            report.peakResidentBytes = MootAIBenchProcess.peakResidentBytes()
            report.stressProcess = stressing?.processIdentifier
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.sortedKeys]
            print(String(decoding: try encoder.encode(report), as: UTF8.self))
        }

        /// The kind's inputs from `lines` (and the descriptor or worker options).
        private func parse(_ lines: [String]) throws -> Parsed {
            switch kind {
            case "encoder":
                return .encoder(lines)
            case "pair":
                return .pair(try lines.map { line in
                    let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
                    guard parts.count == 2 else { throw ValidationError("a pair line is query<TAB>passage") }
                    return (query: parts[0], passage: parts[1])
                })
            case "classifier":
                return try Self.classifierInputs(descriptor: Data(contentsOf: URL(fileURLWithPath: model)), lines: lines)
            case "nuextract":
                guard !nuExtract.isEmpty else { throw ValidationError("nuextract takes the extractor's options after --") }
                return .nuextract(lines, try NuExtract.parse(nuExtract).engineConfiguration())
            default:
                throw ValidationError("--kind is encoder, pair, classifier or nuextract")
            }
        }

        static func classifierInputs(descriptor: Data, lines: [String]) throws -> Parsed {
            .classifier(try? ModelPackageDescriptor.decodeJSON(descriptor),
                        try lines.map { try MootAIBenchProcess.classification(Data($0.utf8)) })
        }
    }
}
#endif
