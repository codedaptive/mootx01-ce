import Foundation
import Testing
import FactExtractionKit

@Suite struct TemplateAdapterTableTests {
    @Test func fixtureRows() throws {
        let table = try TemplateAdapterTable(json: Self.fixtureData())
        #expect(table.rows.count == 40)
        let expected: [(String, String, TemplateAdapterPick)] = [
            ("decision", "E-v59", .measured),
            ("tool_behavior", "E-v66", .measured),
            ("identifier", "E-v61", .measured),
            ("assistant_info", "E-v72", .measured),
            ("correction", "E-v71", .measured),
            ("configuration", "E-v62", .measured),
            ("age", "E-v65", .assigned(.noEvidence)),
            ("contact", "E-v65", .assigned(.noPositives)),
            ("issue", "E-v59", .assigned(.tie)),
            ("relationship", "E-v65", .assigned(.tie)),
        ]
        for (template, adapterID, pick) in expected {
            #expect(table.row(for: template) == TemplateAdapterRow(template: template, adapterID: adapterID, pick: pick))
        }
        for template in [
            "attribute", "characteristic", "commitment", "confirmation", "event", "pattern",
            "possession", "preference", "routine", "schedule", "terms", "work_event",
        ] {
            #expect(table.row(for: template) == TemplateAdapterRow(template: template, adapterID: nil, pick: .base), "\(template)")
        }
        #expect(table.row(for: "absent") == nil)
    }

    @Test(arguments: ["decision", "tool_behavior", "age", "terms", "pattern", "metric", "identifier", "rule_policy", "absent"])
    func chooserCases(template: String) async throws {
        let data = try Self.fixtureData()
        let table = try TemplateAdapterTable(json: data)
        let cases = try JSONDecoder().decode(Fixture.self, from: data).cases
        #expect(cases.count == 9)
        #expect(cases.contains { $0.serve_base == true })
        #expect(cases.contains { $0.reason == "adapter E-v61 not installed" })
        #expect(cases.contains { $0.reason == "no adapter for absent" })
        let item = try #require(cases.first { $0.template == template })
        let loader = StandInLoader(result: try Self.load(item))
        let choice = await chooseTemplateAdapter(template: item.template, table: table, loader: loader)
        let asked = await loader.asked
        if item.serve_base == true {
            #expect(choice == .serveBase)
        } else if let adapter = item.adapter {
            #expect(choice == .serve(adapterID: adapter))
        } else {
            let reason = try #require(item.reason)
            #expect(choice == .unavailable(reason: reason))
        }
        if item.serve_base == true || item.reason?.hasPrefix("no adapter for") == true {
            #expect(asked.isEmpty)
        } else {
            let row = try #require(table.row(for: item.template))
            #expect(asked == [try #require(row.adapterID)])
        }
    }

    static let rowShapes: [(String?, TemplateAdapterPick, String, String)] = [
        ("E-v65", .base, #"{"rows":[{"template":"age","adapter":"E-v65","picked":"base"}]}"#,
         "template adapter table row age picks base but names adapter E-v65"),
        (nil, .measured, #"{"rows":[{"template":"age","picked":"measured"}]}"#,
         "template adapter table row age names no adapter"),
    ]

    @Test(arguments: TemplateAdapterTableTests.rowShapes)
    func rowShapeRefused(adapterID: String?, pick: TemplateAdapterPick, json: String, message: String) throws {
        let row = TemplateAdapterRow(template: "age", adapterID: adapterID, pick: pick)
        #expect(throws: FactExtractionError.invalidRequest(message)) {
            try TemplateAdapterTable(rows: [row])
        }
        do {
            _ = try TemplateAdapterTable(json: Data(json.utf8))
            Issue.record("Expected invalid row shape refusal")
        } catch let FactExtractionError.invalidRequest(actual) {
            #expect(actual.contains(message))
        }
        let base = try TemplateAdapterTable(json: Data(#"{"rows":[{"template":"age","picked":"base"}]}"#.utf8))
        #expect(base.row(for: "age") == TemplateAdapterRow(template: "age", adapterID: nil, pick: .base))
    }

    @Test func duplicateTemplateRefused() {
        let rows = ["E-v65", "E-v59"].map { TemplateAdapterRow(template: "age", adapterID: $0, pick: .measured) }
        #expect(throws: FactExtractionError.invalidRequest("template adapter table names age twice")) {
            try TemplateAdapterTable(rows: rows)
        }
    }
}
