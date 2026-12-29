import Testing
import GeniusLocusKit
@testable import AriaResident

@Suite("Fact extraction startup report")
struct FactExtractionStartupReportTests {
    @Test("the master setting and a failed read give the setting, the master flag and the line", arguments: [
        (FactExtractionStartupReport(master: .on), EstatePreferenceValue.on, true, String?.none),
        (FactExtractionStartupReport(master: .off), .off, false, "AriaResident: fact extraction off"),
        (FactExtractionStartupReport(masterReadFailure: "disk I/O"), .off, false,
         "AriaResident: fact extraction master read failed (disk I/O); fact extraction off"),
    ])
    func report(
        report: FactExtractionStartupReport, setting: EstatePreferenceValue, masterOn: Bool, line: String?
    ) {
        #expect(report.setting == setting)
        #expect(report.masterOn == masterOn)
        #expect(report.line == line)
    }

    @Test("the standing field names the master and the extractor", arguments: [
        (EstatePreferenceValue.on, true, "factExtraction=on extractor=built"),
        (.on, false, "factExtraction=on extractor=none"),
        (.off, true, "factExtraction=off extractor=built"),
        (.off, false, "factExtraction=off extractor=none"),
    ])
    func standingField(master: EstatePreferenceValue, extractorBuilt: Bool, field: String) {
        #expect(FactExtractionStartupReport(master: master).standingField(extractorBuilt: extractorBuilt) == field)
    }
}
