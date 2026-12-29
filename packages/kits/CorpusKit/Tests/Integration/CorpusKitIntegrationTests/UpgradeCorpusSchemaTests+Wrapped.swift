import CorpusKit
import CorpusKitTestSupport
import PersistenceKit
import Testing

extension UpgradeCorpusSchemaTests {
    @Test func wrappedStoreMigratesLikeItsBase() async throws {
        var upgraded: [BundleStoreSnapshot] = []
        for wrapped in [false, true] {
            let base = try makeScratchStorage()
            try await LegacyBundleFixture.buildLegacyV3BundleStore(storage: base)
            let target: any Storage = wrapped ? CorpusKitSync.inboundStorage(wrapping: base) : base
            try await upgrade(target)
            try await upgraded.append(bundleStoreSnapshot(base))
            await base.close()
        }
        #expect(upgraded.map(\.version) == [5, 5])
        #expect(upgraded[0].rows["chunks"]?.count == 2)
        #expect(upgraded[0] == upgraded[1])
    }
}
