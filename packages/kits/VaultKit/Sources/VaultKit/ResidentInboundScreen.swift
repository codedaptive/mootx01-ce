import Foundation
import MootProductIdentity
import OSLog

/// The resident inbound screen on a note's own frontmatter marks (SPEC § 6,
/// Automated mode). It rejects a note with a mis-cased `sensitivity` or
/// `exportability` key, a private or unrecognised exportability label, or a
/// restricted, secret or unrecognised sensitivity label; an empty label is no mark.
enum ResidentInboundScreen {

    private static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "VaultKit.ResidentService")

    /// The notes that pass the screen, in their input order.
    static func markedSurvivors(_ notes: [NoteIR]) -> [NoteIR] {
        notes.filter { note in
            if note.frontmatter.keys.contains(where: { key in
                (key != "sensitivity" && key.lowercased() == "sensitivity") ||
                (key != "exportability" && key.lowercased() == "exportability")
            }) {
                Self.log.notice("VaultResidentService: inbound note rejected (mis-cased label key): \(note.stableSourceKey, privacy: .private).md")
                return false
            }
            if let label = note.frontmatter["exportability"], !label.isEmpty {
                let exportability = DrawerMapping.exportability(fromLabel: label)
                if exportability == nil || exportability == .private_ {
                    Self.log.notice("VaultResidentService: inbound note rejected (private or unrecognised exportability): \(note.stableSourceKey, privacy: .private).md")
                    return false
                }
            }
            if let label = note.frontmatter["sensitivity"], !label.isEmpty {
                let sensitivity = DrawerMapping.sensitivity(fromLabel: label)
                if sensitivity == nil || sensitivity == .restricted || sensitivity == .secret {
                    Self.log.notice("VaultResidentService: inbound note rejected (restricted, secret or unrecognised sensitivity): \(note.stableSourceKey, privacy: .private).md")
                    return false
                }
            }
            return true
        }
    }
}
