import Foundation
import Testing
import FactExtractionKit

extension TemplateAdapterTableTests {
    struct Fixture: Decodable {
        struct Case: Decodable {
            let template: String
            let load: String
            let refusal: String?
            let adapter: String?
            let reason: String?
            let serve_base: Bool?
        }
        let cases: [Case]
    }

    actor StandInLoader: TemplateAdapterLoader {
        let result: TemplateAdapterLoad
        private(set) var asked: [String] = []

        init(result: TemplateAdapterLoad) { self.result = result }

        func load(adapterID: String) async -> TemplateAdapterLoad {
            asked.append(adapterID)
            return result
        }
    }

    static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .appendingPathComponent("Conformance")

    static func fixtureData() throws -> Data {
        try Data(contentsOf: conformance.appendingPathComponent("template_adapter_table_v1.json"))
    }

    static func load(_ item: Fixture.Case) throws -> TemplateAdapterLoad {
        switch item.load {
        case "loaded": return .loaded
        case "not_installed": return .notInstalled
        default:
            try #require(item.load == "refused")
            return .refused(reason: try #require(item.refusal))
        }
    }
}
