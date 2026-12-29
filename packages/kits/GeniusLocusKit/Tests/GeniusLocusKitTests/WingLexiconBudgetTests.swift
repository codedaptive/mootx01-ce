import Testing
@testable import GeniusLocusKit

@Suite("Wing lexicon budget")
struct WingLexiconBudgetTests {
    @Test func budgetDefaultsAndIsPerCoordinator() async {
        let first = GeniusLocusKit()
        #expect(await first.wingLexiconBudget == 4_096)
        await first.setWingLexiconBudgetForTests(8)
        #expect(await first.wingLexiconBudget == 8)

        let second = GeniusLocusKit()
        #expect(await second.wingLexiconBudget == 4_096)
    }
}
