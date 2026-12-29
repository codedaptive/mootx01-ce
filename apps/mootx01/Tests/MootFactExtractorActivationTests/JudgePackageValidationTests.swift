#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
@testable import GeniusLocusKit
import ModelRuntimeKit
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

@Test("Install validation refuses an extractor whose measured peak exceeds the process budget")
func installValidationRefusesOverBudgetExtractor() throws {
    let huge = Int64(1) << 62
    let tiny = try InstalledPackageActivationTests.tinyPackage()
    defer { try? FileManager.default.removeItem(at: tiny.root) }
    try Data(#"{"schema_version":1,"precision":"q4","weights_id":"\#(InstalledPackageActivationTests.weights)","prefill_tokens":1024,"measured_peak_bytes":\#(huge)}"#.utf8)
        .write(to: tiny.root.appendingPathComponent(NuExtractExportReceipt.fileName))
    // The record is rewritten over the package's files alone, not over its earlier self.
    try FileManager.default.removeItem(at: tiny.root.appendingPathComponent(InstalledModelPackage.fileName))
    try InstalledPackageActivationTests.writeRecord(tiny.root, kind: "extractor")
    #expect(throws: FactExtractionError.invalidRequest("the extractor package is refused (resourceDenied)")) {
        _ = try ProcessModelRuntime.validateInstalledPackage(kind: "extractor", directory: tiny.root, selectorDirectory: nil)
    }
}
#endif
