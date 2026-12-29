import Foundation
import Testing
@testable import LocusKit

extension ConsolidationTransactionTests {
    // MARK: - Privacy marks inherit (LOCUSKIT_SPEC § operationalBitmap bit 30)

    /// A vague drawer built from a vault-class constituent must carry bit 30;
    /// LocusKit refuses one that does not and files one that does.
    @Test("consolidateTransactionally refuses a vague drawer without a constituent's vault-class bit 30")
    func consolidate_requiresInheritedVaultClass() async throws {
        let (store, url) = try await makeStore()
        let vault = Drawer(id: TestStorage.tid("vc-1"), content: "vault content", parentNodeId: "test-parent",
                           addedBy: "newton", filedAt: t(1_700_000_000), embeddingModelID: "test-model-v1",
                           operationalBitmap: DrawerFeatureFlags.isVaultClass.rawValue)
        let d2 = episodicDrawer(id: "vc-2")
        let d3 = episodicDrawer(id: "vc-3")
        for d in [vault, d2, d3] { try await store.addDrawer(d, now: TestInstant.now) }
        let ids = [vault.id, d2.id, d3.id]
        await #expect(throws: LocusKitError.self) {
            try await store.consolidateTransactionally(vagueDrawer: vagueDrawer(id: "vc-v1"), constituentIDs: ids,
                                                       addedBy: "newton", now: t(1_700_002_000))
        }
        let marked = Drawer(id: TestStorage.tid("vc-v2"), content: "vague summary", parentNodeId: "test-parent",
                            addedBy: "newton", filedAt: t(1_700_001_000), embeddingModelID: "test-model-v1",
                            operationalBitmap: DrawerFeatureFlags.isVague.rawValue | DrawerFeatureFlags.isVaultClass.rawValue)
        try await store.consolidateTransactionally(vagueDrawer: marked, constituentIDs: ids,
                                                   addedBy: "newton", now: t(1_700_002_000))
        #expect(try await store.getDrawer(id: marked.id)?.isVaultClass == true)

        // An unmarked constituent that matches the vault-import rule (channel
        // importedFile, actor not the JSON or palace importer) is vault-sourced, so the
        // floor refuses an unmarked vague drawer too.
        let imported = Drawer(id: TestStorage.tid("vc-4"), content: "imported vault content", parentNodeId: "test-parent",
                              addedBy: "vault-author", filedAt: t(1_700_000_000), embeddingModelID: "test-model-v1",
                              operationalBitmap: Int64(CaptureChannel.importedFile.rawValue))
        let d5 = episodicDrawer(id: "vc-5")
        let d6 = episodicDrawer(id: "vc-6")
        for d in [imported, d5, d6] { try await store.addDrawer(d, now: TestInstant.now) }
        #expect(try await store.getDrawer(id: imported.id)?.isVaultClass == false, "the constituent is unmarked")
        await #expect(throws: LocusKitError.self) {
            try await store.consolidateTransactionally(vagueDrawer: vagueDrawer(id: "vc-v3"),
                                                       constituentIDs: [imported.id, d5.id, d6.id],
                                                       addedBy: "newton", now: t(1_700_003_000))
        }
        // The same constituents file a marked vague drawer, so the refusal
        // above is the floor and not another precondition.
        let markedFromImported = Drawer(id: TestStorage.tid("vc-v4"), content: "vague summary", parentNodeId: "test-parent",
                                        addedBy: "newton", filedAt: t(1_700_001_000), embeddingModelID: "test-model-v1",
                                        operationalBitmap: DrawerFeatureFlags.isVague.rawValue | DrawerFeatureFlags.isVaultClass.rawValue)
        try await store.consolidateTransactionally(vagueDrawer: markedFromImported,
                                                   constituentIDs: [imported.id, d5.id, d6.id],
                                                   addedBy: "newton", now: t(1_700_004_000))
        #expect(try await store.getDrawer(id: markedFromImported.id)?.isVaultClass == true)
    }
}
