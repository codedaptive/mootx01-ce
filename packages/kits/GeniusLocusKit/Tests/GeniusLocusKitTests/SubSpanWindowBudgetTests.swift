import CorpusKit
import Testing
@testable import GeniusLocusKit

@Suite("Sub-span window budget")
struct SubSpanWindowBudgetTests {
    @Test func budgetDefaultsAndIsPerCoordinator() async {
        let first = GeniusLocusKit()
        #expect(await first.subSpanBudget == SubSpanBudget(maxRecordBytes: 16_384, maxWindows: 1_024))
        await first.setSubSpanWindowBudgetForTests(2)
        #expect(await first.subSpanBudget == SubSpanBudget(maxRecordBytes: 16_384, maxWindows: 2))

        let second = GeniusLocusKit()
        #expect(await second.subSpanBudget == SubSpanBudget(maxRecordBytes: 16_384, maxWindows: 1_024))
    }
}
