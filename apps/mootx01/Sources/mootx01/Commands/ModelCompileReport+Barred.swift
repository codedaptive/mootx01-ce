import Foundation
import ModelRuntimeKit

extension ModelCompileReport {
    private static let barred = " on gpu: barred by an engine refusal"
    private static let onGPU = " on gpu: "

    private init(lines: [String]) {
        self.lines = lines
    }

    var isBarred: Bool {
        lines.contains { $0.hasSuffix(Self.barred) }
    }

    func replacingBarred(with rerun: ModelCompileReport) -> ModelCompileReport {
        let kept = lines.map { line in
            guard line.hasSuffix(Self.barred) else { return line }
            let model = String(line.dropLast(Self.barred.count))
            return rerun.lines.first { $0.hasPrefix(model + Self.onGPU) } ?? line
        }
        let models = Set(lines.compactMap { line in
            Self.model(of: line).flatMap { line.hasPrefix($0 + Self.onGPU) ? $0 : nil }
        })
        let added = rerun.lines.filter { line in
            line.range(of: Self.onGPU).map { !models.contains(String(line[..<$0.lowerBound])) } ?? false
        }
        return ModelCompileReport(lines: kept + added)
    }

    private static func model(of line: String) -> String? {
        ModelComputeUnit.allCases.compactMap { line.range(of: " on \($0.rawValue): ") }
            .min { $0.lowerBound < $1.lowerBound }
            .map { String(line[..<$0.lowerBound]) }
    }
}
