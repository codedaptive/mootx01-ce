#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit

extension ProcessModelRuntime {
    static func judgeDescriptor(directory: URL, selectorDirectory: URL?) throws
        -> (descriptor: ModelPackageDescriptor, templateSHA256: String) {
        guard let selectorDirectory else {
            throw FactExtractionError.invalidRequest("a judge package needs the finder package installed first")
        }
        let digest: String
        do { digest = try SelectorTemplatePackage.installedLibrary(directory: selectorDirectory).digest }
        catch {
            throw FactExtractionError.invalidRequest("the finder package's template library is refused: \(refusalReason(error))")
        }
        let package = try FactJudgePackage(directory: directory, templateSHA256: digest)
        do { return (try FactJudgeRuntime.descriptor(package: package), digest) }
        catch let failure as RuntimeFailure {
            throw FactExtractionError.invalidRequest("the judge package is refused (\(failure))")
        }
    }
}
#endif
