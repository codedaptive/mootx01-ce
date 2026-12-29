#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit
import Testing
@testable import MootFactExtractorActivation

@Suite("Compile descriptors")
struct CompileDescriptorsTests {
    enum Placed: Sendable {
        case extractor, unnamedPrecision, unrecorded, unknownKind
    }

    struct Compiled: Equatable {
        let architecture: String
        let precision: String
        let judgeTemplateSHA256: String?
        let units: [ModelComputeUnit]
    }

    static func place(_ placed: Placed) throws -> URL {
        switch placed {
        case .extractor:
            return try InstalledPackageActivationTests.tinyPackage().root
        case .unnamedPrecision:
            return try InstalledPackageActivationTests.tinyPackage(assetName: "tiny.aimodel").root
        case .unrecorded, .unknownKind:
            let root = FileManager.default.temporaryDirectory.appendingPathComponent("compile-\(UUID().uuidString)")
            try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
            try Data("x".utf8).write(to: root.appendingPathComponent("weights.bin"))
            if placed == .unknownKind { try InstalledPackageActivationTests.writeRecord(root, kind: "basis") }
            return root
        }
    }

    @Test("A package's compile descriptors and units ladder; no record or an unknown kind is refused", arguments: [
        (Placed.extractor, nil, .success([Compiled(architecture: "nuextract-coreai-tiny", precision: "q4",
                                                 judgeTemplateSHA256: nil, units: [.gpu, .cpu])])),
        (.unnamedPrecision, "q8", .success([Compiled(architecture: "nuextract-coreai-tiny", precision: "q8",
                                                    judgeTemplateSHA256: nil, units: [.gpu, .cpu])])),
        (.unrecorded, nil, .failure(.invalidRequest("installed model package has no install record"))),
        (.unknownKind, nil, .failure(.invalidRequest("packages of kind basis do not compile ahead"))),
    ] as [(Placed, String?, Result<[Compiled], FactExtractionError>)])
    func compileDescriptors(placed: Placed, setting: String?, expected: Result<[Compiled], FactExtractionError>) throws {
        let directory = try Self.place(placed)
        defer { try? FileManager.default.removeItem(at: directory) }
        switch expected {
        case .success(let compiled):
            let descriptors = try ProcessModelRuntime.compileDescriptors(packageDirectory: directory,
                                                                         selectorDirectory: nil, coreAIPrecision: setting)
            #expect(descriptors.map { Compiled(architecture: $0.descriptor.architecture, precision: $0.descriptor.precision,
                                                judgeTemplateSHA256: $0.judgeTemplateSHA256, units: $0.units) }
                .sorted { $0.architecture < $1.architecture } == compiled)
        case .failure(let error):
            #expect(throws: error) {
                _ = try ProcessModelRuntime.compileDescriptors(packageDirectory: directory, selectorDirectory: nil,
                                                              coreAIPrecision: setting)
            }
        }
    }

    @Test("A required-model name names the span encoder or the pair scorer; any other name neither", arguments: [
        ("arctic-embed-s-w60", RequiredEncoder?.some(.spanEncoder)),
        ("ms-marco-minilm-l6-cross-v1", .pairScorer),
        ("minilm-l6-v2-w60", nil),
        ("kgf-judge", nil),
    ] as [(String, RequiredEncoder?)])
    func requiredEncoder(name: String, expected: RequiredEncoder?) {
        #expect(RequiredEncoder(name: name) == expected)
    }
}
#endif
