import Foundation
import ModelRuntimeKit

struct ModelCompileReport: Equatable, Sendable {
    enum Termination: Equatable, Sendable {
        case exited(Int32)
        case signal(Int32)
        case launchFailed(String)
    }

    let lines: [String]

    init(packageDirectory: URL, units: [ModelComputeUnit], output: String, termination: Termination) {
        let outputLines = output.split(separator: "\n").map(String.init)
        let reported = outputLines.filter { !$0.isEmpty && !$0.hasPrefix("compiling ") }
        let death: String? = switch termination {
        case .exited(0): nil
        case .exited(let status): "\(status)"
        case .signal(let signal): "signal \(signal)"
        case .launchFailed(let error): error
        }
        guard let death else {
            lines = reported
            return
        }
        let failure = "failed, mootai exited (\(death))"
        let open = outputLines.filter { $0.hasPrefix("compiling ") }.map { String($0.dropFirst("compiling ".count)) }
            .filter { pair in !reported.contains { $0.hasPrefix("\(pair): ") } }
        guard !open.isEmpty else {
            lines = reported + units.filter { unit in !reported.contains { $0.contains(" on \(unit.rawValue): ") } }
                .map { "\(packageDirectory.lastPathComponent) on \($0.rawValue): \(failure)" }
            return
        }
        let closed = reported + open.map { "\($0): \(failure)" }
        lines = closed + units.map { "\(packageDirectory.lastPathComponent) on \($0.rawValue)" }
            .filter { pair in !closed.contains { $0.hasPrefix("\(pair): ") } }
            .map { "\($0): \(failure)" }
    }

    var suffix: String {
        lines.isEmpty ? "" : "; compile: " + lines.joined(separator: ", ")
    }
}
