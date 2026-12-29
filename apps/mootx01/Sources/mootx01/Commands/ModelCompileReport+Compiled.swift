import Foundation
import ModelRuntimeKit

extension ModelCompileReport {
    static func compiled(by compile: ModelPackageInstaller.CompilePackage, directory: URL, selector: URL?,
                         units: [ModelComputeUnit]) async -> ModelCompileReport {
        let first = await compile(directory, selector, units)
        guard first.isBarred else { return first }
        return first.replacingBarred(with: await compile(directory, selector, [.gpu]))
    }
}
