#if os(macOS)
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import Testing
@testable import mootx01

extension DrainClosesEstateTests.UpgradeRefreshManifestKeyOrderTests {
    /// Upgrade reports pending distinctly so the encryption migration can proceed.
    @Test("Pending refresh reports pending")
    func pendingRefreshReportsPending() throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try Data("SQLite format 3\u{0} and a body".utf8).write(to: scratch.record.databaseURL)

        let outcome = UpgradeCommand.refreshManifest(
            estate: scratch.record, admission: Self.admission, now: Self.now, provideKey: nil,
            refresh: { _, _, _, _, _ in .pending })

        #expect(outcomeLabel(outcome) == "pending")
    }
}
#endif
