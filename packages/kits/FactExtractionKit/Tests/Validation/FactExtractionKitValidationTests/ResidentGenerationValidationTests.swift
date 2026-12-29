#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

@Suite("Resident generation validation", .enabled(if: ProcessInfo.processInfo.environment["MOOT_LORA_COREAI_BASE_DIR"] != nil))
struct ResidentGenerationValidationTests {
    @Test func generateInstalledAdapter() async throws {
        let env = ProcessInfo.processInfo.environment
        let table = try TemplateAdapterTable(json: Data(contentsOf: URL(fileURLWithPath: try #require(env["MOOT_LORA_TABLE"]))))
        let template = try #require(env["MOOT_LORA_TEMPLATE"])
        let row = try #require(table.row(for: template))
        let adapterID = row.adapterID ?? "zero"
        let adapterDirectory: URL? = if row.adapterID != nil {
            URL(fileURLWithPath: try #require(env["MOOT_LORA_ADAPTER_DIR"]), isDirectory: true)
        } else {
            nil
        }
        let fixture = try await ResidentGenerationFixture(environment: env, table: table,
            locate: { $0 == adapterID ? adapterDirectory : nil })
        let output = try await fixture.engine.generate(fixture.prompt, template: template)
        try fixture.validate(output, adapterID: adapterID)
    }
}
#endif
