import Testing
@testable import GeniusLocusKit

@Suite("Reindex max jobs")
struct ReindexMaxJobsTests {
    @Test func reindexMaxJobsDefaultsAndIsPerCoordinator() async {
        let first = GeniusLocusKit()
        #expect(await first.reindexMaxJobs == 10_000)
        await first.setReindexMaxJobsForTests(2)
        #expect(await first.reindexMaxJobs == 2)

        let second = GeniusLocusKit()
        #expect(await second.reindexMaxJobs == 10_000)
    }
}
