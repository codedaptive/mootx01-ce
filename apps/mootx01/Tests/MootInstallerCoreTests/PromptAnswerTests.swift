import Testing
import MootInstallerCore

@Suite("Prompt answer")
struct PromptAnswerTests {
    @Test(arguments: [
        ("y", PromptAnswer.yes), ("YES", .yes), (" yes ", .yes), ("\tY", .yes),
        ("yeah", .no), ("", .no), ("n", .no), ("all", .no), ("y\u{FFFD}", .no),
    ])
    func yesNoRows(line: String, expected: PromptAnswer) {
        #expect(PromptAnswer(yesNo: line) == expected)
    }

    @Test(arguments: [
        ("all", PromptAnswer.all), ("ALL", .all), ("y", .yes), (" yes ", .yes),
        ("n", .no), ("", .no), ("yeah", .no),
    ])
    func sweepRows(line: String, expected: PromptAnswer) {
        #expect(PromptAnswer(sweep: line) == expected)
    }
}
