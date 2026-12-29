import Foundation
import ModelRuntimeKit
import MootFactExtractorActivation

extension RequiredModels {
    static func line(after outcome: Outcome, modelsDirectory: URL, compile: ModelPackageInstaller.CompilePackage?) async
        -> String {
        let placed: String? = switch outcome {
        case .unchanged(let id), .installed(let id, _): id
        case .refused, .releaseMissing, .releaseUnauthorized, .releaseCredentialsRefused: nil
        }
        guard let compile, let placed, RequiredEncoder(name: placed) != nil else { return outcome.line }
        return outcome.line + (await ModelCompileReport.compiled(
            by: compile, directory: modelsDirectory.appendingPathComponent(placed, isDirectory: true), selector: nil,
            units: ModelComputeUnit.allCases)).suffix
    }
}
