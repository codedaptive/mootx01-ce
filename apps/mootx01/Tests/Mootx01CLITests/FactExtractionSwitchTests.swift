import ArgumentParser
import Testing
@testable import mootx01

@Suite struct FactExtractionSwitchTests {
    @Test(arguments: [
        ("on", Optional(true), Optional<String>.none),
        ("off", Optional(false), Optional<String>.none),
        ("yes", nil, "invalid value 'yes' for 'fact-extraction'; allowed: on, off"),
        ("ON", nil, "invalid value 'ON' for 'fact-extraction'; allowed: on, off"),
        ("", nil, "invalid value '' for 'fact-extraction'; allowed: on, off"),
    ])
    func enabledParsing(value: String, expected: Bool?, message: String?) throws {
        if let expected {
            #expect(try FactExtractionSwitch.enabled(parsing: value) == expected)
        } else {
            let error = #expect(throws: ValidationError.self) {
                try FactExtractionSwitch.enabled(parsing: value)
            }
            #expect(error?.message == message)
        }
    }

    @Test(arguments: [(true, "fact-extraction on"), (false, "fact-extraction off")])
    func line(enabled: Bool, expected: String) {
        #expect(FactExtractionSwitch.line(enabled: enabled) == expected)
    }

    @Test func allowedKeyListStartsWithFactExtraction() {
        #expect(allowedKeyList.hasPrefix("fact-extraction, fact_extraction, consolidation, "))
    }
}
