import Foundation
import ModelRuntimeKit

enum MootAICompileLine {
    static func announce(model: String, unit: ModelComputeUnit) -> String {
        "compiling \(model) on \(unit.rawValue)"
    }

    static func line(_ compile: ModelUnitCompile) -> String {
        let outcome = switch compile.outcome {
        case .compiled: "compiled"
        case .alreadyCompiled: "already compiled"
        case .nothingToCompile: "nothing to compile"
        case .failed(let reason): "failed, \(reason)"
        case .barredByEngineRefusal: "barred by an engine refusal"
        }
        return "\(compile.model) on \(compile.unit.rawValue): \(outcome)"
    }

    static func failed(packageDirectory: URL, units: [ModelComputeUnit], reason: String) -> [String] {
        units.map { "\(packageDirectory.lastPathComponent) on \($0.rawValue): failed, \(reason)" }
    }
}
