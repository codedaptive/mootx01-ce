#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CorpusKitProviders
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Synchronization

/// What `mootai bench` does as a process: the stack sample, the peak memory,
/// the stress process, and the classifier inputs' JSON.
enum MootAIBenchProcess {
    /// Seconds the stress process gets to load its model before the bench starts.
    static let stressHeadStart = 5
    static let sampleSeconds = 2
    /// Seconds the timed items run at least: the sample's length and a margin, so the sample sees them run.
    static let sampledItemSeconds = Double(sampleSeconds) + 0.5
    /// Stack frames that mean the Neural Engine ran (Core AI's engine dispatch and its driver).
    static let neuralEngineMarks = ["ANERegionCallOpHandler", "H11ANE", "ANEServices", "AppleNeuralEngine", "_ANEClient"]
    /// Stack frames that mean the GPU ran (Metal command buffers and the GPU driver).
    static let gpuMarks = ["MTLCommandBuffer", "AGXMetal", "IOGPU", "MTLDevice"]

    /// `sample <this process> 2` started once the model has loaded.
    final class Sampler: Sendable {
        private let process = Mutex<Process?>(nil)
        private let file = FileManager.default.temporaryDirectory.appendingPathComponent("mootai-sample-\(UUID().uuidString).txt")

        func start() {
            let sample = Process()
            sample.executableURL = URL(fileURLWithPath: "/usr/bin/sample")
            sample.arguments = ["\(ProcessInfo.processInfo.processIdentifier)", "\(MootAIBenchProcess.sampleSeconds)",
                                "-file", file.path]
            sample.standardOutput = FileHandle.nullDevice
            sample.standardError = FileHandle.nullDevice
            guard (try? sample.run()) != nil else { return }
            process.withLock { $0 = sample }
        }

        /// The marks the sample caught; nil when no sample ran.
        func finish() -> ModelBenchStackSample? {
            guard let sample = process.withLock({ $0 }) else { return nil }
            // Poll isRunning, not waitUntilExit: on a concurrency pool thread its run-loop wait can outlive the child.
            while sample.isRunning { usleep(10_000) }
            defer { try? FileManager.default.removeItem(at: file) }
            guard let text = try? String(contentsOf: file, encoding: .utf8) else { return nil }
            return MootAIBenchProcess.count(sampleText: text)
        }
    }

    /// The marks in a `sample` report's call graph only: the summary sections
    /// and the "Binary Images" list after it name the engine's frameworks
    /// whether they ran or not.
    static func count(sampleText: String) -> ModelBenchStackSample {
        let lines = sampleText.split(separator: "\n", omittingEmptySubsequences: false)
        let graph = lines.drop { !$0.hasPrefix("Call graph:") }.dropFirst()
            .prefix { !$0.hasPrefix("Total number in stack") && !$0.hasPrefix("Binary Images:") }
        let count = { (marks: [String]) in graph.filter { line in marks.contains { line.contains($0) } }.count }
        return ModelBenchStackSample(neuralEngineFrames: count(neuralEngineMarks), gpuFrames: count(gpuMarks))
    }

    /// Reads flag-position tokens as the parser does, splitting at the first `=`.
    /// Replaces `--stress` or `--stress=` with `--hold` and keeps either hold form.
    /// Drops `--gpu-first` and its value: a nonempty attached value belongs to that
    /// token alone; an empty or absent attached value consumes the next token.
    /// Other value options copy that next token verbatim, or keep only the token
    /// when its attached value is nonempty. The subcommand, flag-position `--`
    /// and all forwarded arguments stay verbatim.
    static func stressArguments(_ arguments: [String]) -> [String] {
        var iterator = arguments.makeIterator()
        var kept = iterator.next().map { [$0] } ?? []
        while let argument = iterator.next() {
            if argument == "--" {
                kept.append(argument)
                kept.append(contentsOf: iterator)
                break
            }
            let parts = argument.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false)
            let name = parts[0]
            let separateValue = name != "--stress" && name != "--hold" && (parts.count == 1 || parts[1].isEmpty)
            if name == "--gpu-first" {
                if separateValue { _ = iterator.next() }
                continue
            }
            kept.append(name == "--stress" ? "--hold" : argument)
            if separateValue, let value = iterator.next() {
                kept.append(value)
            }
        }
        return kept
    }

    /// This process's peak resident memory (`getrusage`; bytes on macOS).
    static func peakResidentBytes() -> Int64? {
        var usage = rusage()
        guard getrusage(RUSAGE_SELF, &usage) == 0 else { return nil }
        return Int64(usage.ru_maxrss)
    }

    /// A second `mootai bench` of this executable with the same model and
    /// inputs (`stressArguments`): it holds the model on the Neural Engine
    /// until killed, or until this process has gone.
    static func startStress() throws -> Process {
        let stress = Process()
        guard let executable = Bundle.main.executableURL else { throw ValidationError("no path to this executable") }
        stress.executableURL = executable
        stress.arguments = stressArguments(Array(CommandLine.arguments.dropFirst()))
        stress.standardOutput = FileHandle.nullDevice
        stress.standardError = FileHandle.nullDevice
        try stress.run()
        return stress
    }

    /// A classifier input line: `text`, `labels` [`id`, `text`], `multiLabel`,
    /// `taskRecipe`, `limit`.
    static func classification(_ line: Data) throws -> ClassificationRequest {
        struct Line: Decodable {
            struct Label: Decodable { let id: String; let text: String }
            let text: String
            let labels: [Label]
            let multiLabel: Bool
            let taskRecipe: String
            let limit: Int
        }
        let parsed = try JSONDecoder().decode(Line.self, from: line)
        return ClassificationRequest(requestID: UUID(), text: parsed.text,
                                     labels: parsed.labels.map { RuntimeLabel(id: $0.id, text: $0.text) },
                                     multiLabel: parsed.multiLabel, taskRecipe: parsed.taskRecipe, limit: parsed.limit,
                                     deadline: Date().addingTimeInterval(3_600))
    }
}
#endif
