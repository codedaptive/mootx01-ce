#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension ProcessModelRuntime {
    public static func compileDescriptors(packageDirectory: URL, selectorDirectory: URL?,
                                          coreAIPrecision: String? = nil) throws
        -> [(descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?, units: [ModelComputeUnit])] {
        guard let record = try InstalledModelPackage.read(directory: packageDirectory) else {
            throw FactExtractionError.invalidRequest("installed model package has no install record")
        }
        try verifyInstalledRecord(in: packageDirectory)
        switch record.kind {
        case "finder":
            return try finderMemberDescriptors(directory: packageDirectory)
                .map { ($0, nil, ModelComputeUnit.allCases) }
        case "judge":
            let judge = try judgeDescriptor(directory: packageDirectory, selectorDirectory: selectorDirectory)
            return [(judge.descriptor, judge.templateSHA256, ModelComputeUnit.allCases)]
        case "extractor":
            let (asset, tokenizer) = try extractorFiles(in: packageDirectory)
            let descriptor = try tinyDescriptor(assetURL: asset, tokenizerURL: tokenizer,
                                                modelVersion: FactExtractorBuilder.bundledModelVersion,
                                                coreAIPrecision: coreAIPrecision)
            return [(descriptor, nil, [.gpu, .cpu])]
        default:
            throw FactExtractionError.invalidRequest("packages of kind \(record.kind) do not compile ahead")
        }
    }
}
#endif
