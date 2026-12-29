import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit

extension FactFinderPackageConformanceTests {
    enum SelectorKind: Sendable { case finders, arctic }

    @Test("a selector package without a receipt file loads", arguments: [
        (SelectorKind.finders, ["age", "birthday", "event", "purchase"]), (.arctic, ["age"]),
    ])
    func aSelectorPackageWithoutAReceiptFileLoads(_ kind: SelectorKind, templates: [String]) throws {
        let root = kind == .finders
            ? try Self.package()
            : try arcticPackage(conformance: TemplateProjectionConformanceTests.conformance, extra: [:])
        defer { try? FileManager.default.removeItem(at: root) }
        let files = try #require(FileManager.default.subpathsOfDirectory(atPath: root.path) as [String]?)
        #expect(!files.contains { $0.hasSuffix("export-receipt.json") })
        #expect(try SelectorTemplatePackage.installedLibrary(directory: root).templates.keys.sorted() == templates)
        if kind == .finders {
            #expect(try FactFinderPackage(directory: root, runtime: "gliclass-coreai").library.templates.keys.sorted()
                == templates)
        }
    }
}
