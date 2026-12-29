#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

@Suite("Resident zero generation validation", .enabled(if: ProcessInfo.processInfo.environment["MOOT_LORA_COREAI_BASE_DIR"] != nil))
struct ResidentZeroGenerationValidationTests {
    @Test func generateZeroAdapter() async throws {
        let fixture = try await ResidentGenerationFixture(environment: ProcessInfo.processInfo.environment,
            table: TemplateAdapterTable(rows: []), locate: { _ in nil })
        let output = try await fixture.engine.generateZero(fixture.prompt)
        try fixture.validate(output, adapterID: "zero")
    }
}
#endif
