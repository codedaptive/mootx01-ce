import Foundation
import Testing
import MootProductIdentity
import MootProductIdentityTestSupport

@Suite struct SettingsFactExtractionCadenceTests {
    @Test(arguments: [
        (nil as String?, 3600),
        (#"{"duties":{}}"# as String?, 3600),
        (#"{"duties":{"fact_extraction_cadence_seconds":0}}"# as String?, 3600),
        (#"{"duties":{"fact_extraction_cadence_seconds":-5}}"# as String?, 3600),
        (#"{"duties":{"fact_extraction_cadence_seconds":"abc"}}"# as String?, 3600),
        (#"{"duties":{"fact_extraction_cadence_seconds":120}}"# as String?, 120),
    ])
    func load_reads_fact_extraction_cadence(contents: String?, expected: Int) throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        if let contents {
            try Data(contents.utf8).write(to: dir.appendingPathComponent("config.json"))
        }
        #expect(MootProductIdentity.Settings.load(configurationDirectory: dir).dutyFactExtractionCadenceSeconds == expected)
    }
}
