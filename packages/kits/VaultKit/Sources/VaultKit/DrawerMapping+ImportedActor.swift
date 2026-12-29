import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.importedActor, the actor a vault import stores for a note.
extension DrawerMapping {

    /// The actor a vault import stores for a note whose frontmatter `addedBy`
    /// is `frontmatter` (nil when absent or empty): `fallback` when absent,
    /// `defaultAddedBy` when it names the JSON importer or the palace importer
    /// (`VaultImportRule.otherImporters`), and the frontmatter's actor
    /// otherwise (p2 ruling R-V1 A). A drawer imported by one of those two and
    /// exported to the vault carries that importer's actor in its frontmatter;
    /// stored as it is, a re-imported copy would fall outside the vault-import
    /// rule (`VaultImportRule.matches`), which keeps a vault drawer's text on
    /// the device even when its vault-class bit is missing. Exact comparison, as
    /// the rule compares.
    static func importedActor(_ frontmatter: String?, fallback: String) -> String {
        guard let actor = frontmatter else { return fallback }
        return VaultImportRule.otherImporters.contains(actor) ? defaultAddedBy : actor
    }
}
