import Foundation

extension ObsidianAdapter {
    /// Derive the OKF `type:` value from a NoteIR kind string.
    ///
    /// Mapping: `"note"→"Note"`, `"fact"→"Fact"`, `"journal"→"Journal"`,
    /// else the kind with its first character uppercased. Deterministic on
    /// export. The `type:` key is not re-parsed into `NoteIR.kind` on import;
    /// `kind` retains its default value after a round-trip.
    static func okfType(from kind: String) -> String {
        switch kind {
        case "note":    return "Note"
        case "fact":    return "Fact"
        case "journal": return "Journal"
        default:
            guard let first = kind.first else { return kind }
            return first.uppercased() + kind.dropFirst()
        }
    }
}
