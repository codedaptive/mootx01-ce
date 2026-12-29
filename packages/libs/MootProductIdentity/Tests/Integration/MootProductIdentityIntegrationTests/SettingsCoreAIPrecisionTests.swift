import Foundation
import Testing
import MootProductIdentity
import MootProductIdentityTestSupport

@Suite struct SettingsCoreAIPrecisionTests {
    @Test(arguments: [
        (#"{"fact_extraction":{"coreai_precision":"q4"}}"#, "q4" as String?),
        (#"{"fact_extraction":{}}"#, nil),
        (#"{"fact_extraction":{"coreai_precision":""}}"#, nil),
        (#"{"fact_extraction":{"coreai_precision":4}}"#, nil),
    ])
    func load_reads_coreai_precision(contents: String, expected: String?) throws {
        let scratch = ScratchDirectories()
        defer { scratch.removeAll() }
        let dir = try scratch.makeDirectory()
        try Data(contents.utf8).write(to: dir.appendingPathComponent("config.json"))
        #expect(MootProductIdentity.Settings.load(configurationDirectory: dir).factExtractionCoreAIPrecision == expected)
    }
}
