import Foundation
import Testing
@testable import LocusKit

/// The vault-import rule (LOCUSKIT_SPEC § operationalBitmap bit 30, The
/// vault-import rule): capture channel `importedFile` and an
/// actor that is not the JSON or palace importer.
@Suite("Vault-import rule", .scratchDirectory)
struct VaultImportRuleTests {

    @Test("the rule is channel importedFile and an actor not in the deny-list")
    func theRule() {
        let imported = Int64(CaptureChannel.importedFile.rawValue)
        let typed = Int64(CaptureChannel.typed.rawValue)
        #expect(VaultImportRule.matches(operationalBitmap: imported, addedBy: "vaultkit-import"))
        #expect(VaultImportRule.matches(operationalBitmap: imported | (1 << 15), addedBy: "claude"),
                "any other actor, other bits ignored")
        #expect(VaultImportRule.matches(operationalBitmap: imported, addedBy: nil), "an unknown actor matches")
        #expect(!VaultImportRule.matches(operationalBitmap: imported, addedBy: VaultImportRule.jsonImporterActor))
        #expect(!VaultImportRule.matches(operationalBitmap: imported, addedBy: VaultImportRule.palaceImporterActor))
        #expect(!VaultImportRule.matches(operationalBitmap: typed, addedBy: "vaultkit-import"))
        #expect(!VaultImportRule.matches(operationalBitmap: imported | 0x20, addedBy: "vaultkit-import"),
                "another raw channel value")
        let drawer = Drawer(content: "c", parentNodeId: "p", addedBy: "vault-author",
                            filedAt: Date(timeIntervalSince1970: 0), embeddingModelID: "e", operationalBitmap: imported)
        #expect(drawer.matchesVaultImportRule && drawer.isVaultSourced)
        // Vault-sourced: the mark or the rule.
        let vault = DrawerFeatureFlags.isVaultClass.rawValue
        #expect(VaultImportRule.isVaultSourced(operationalBitmap: typed | vault, addedBy: VaultImportRule.jsonImporterActor))
        #expect(!VaultImportRule.isVaultSourced(operationalBitmap: imported, addedBy: VaultImportRule.jsonImporterActor))
        #expect(VaultImportRule.otherImporters == ["jsonimportbridge-import", "palacebridge-import"])
    }
}
