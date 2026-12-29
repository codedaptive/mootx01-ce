import Foundation

// Block, one ordered fragment of a note's body.
// MARK: - Block

/// One ordered fragment of a note's body.
///
/// `kind` is an open string vocabulary rather than a closed Swift enum, so the
/// boundary stays language-neutral and an outliner adapter can add a block kind
/// without reshaping `NoteIR`. The degenerate case, a single `"markdown"` block
/// whose `text` is the whole page, is a flat page, which is what the Obsidian
/// adapter emits and consumes.
public struct Block: Codable, Sendable, Equatable {

    /// Open-vocabulary block type. `"markdown"` is the V1 default and
    /// the only kind the Obsidian adapter produces.
    public var kind: String

    /// Verbatim block text. Preserved unchanged across round-trips so
    /// `toIR(fromIR(x)) == x` holds for the fields Obsidian represents.
    public var text: String

    public init(kind: String = "markdown", text: String) {
        self.kind = kind
        self.text = text
    }
}
