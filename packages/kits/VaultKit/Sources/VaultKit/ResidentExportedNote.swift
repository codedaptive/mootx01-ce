import Foundation

/// One note a resident export rendered: its lineage, its vault-relative path, the
/// exact text written there, and the estate body it carries.
struct ResidentExportedNote: Sendable {
    let lineageID: UUID
    let vaultPath: String
    let text: String
    let estateContent: String
}
