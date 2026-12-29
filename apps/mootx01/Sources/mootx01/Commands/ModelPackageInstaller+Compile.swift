import Foundation
import ModelRuntimeKit

extension ModelPackageInstaller {
    func line(after outcome: ModelInstallOutcome, entry: ModelsManifest.Entry, selectorDirectory: URL?) async -> String {
        guard let compile, [.finder, .judge, .extractor].contains(entry.kind) else { return outcome.line }
        switch outcome {
        case .installed, .unchanged:
            let selector = entry.kind == .judge ? (selectorDirectory ?? configuredSelector()) : nil
            let directory = modelsDirectory.appendingPathComponent(entry.id, isDirectory: true)
            let units: [ModelComputeUnit] = entry.kind == .extractor ? [.gpu, .cpu] : ModelComputeUnit.allCases
            return outcome.line
                + (await ModelCompileReport.compiled(by: compile, directory: directory, selector: selector, units: units)).suffix
        case .skipped, .refused:
            return outcome.line
        }
    }
}
