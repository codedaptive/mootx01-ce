import Foundation

/// The Obsidian `VaultAdapter`: Obsidian-flavoured Markdown ⇄ `NoteIR`, and a
/// superset of Google's Open Knowledge Format (OKF) v0.1 in default mode.
///
/// One `.md` file is one `NoteIR`. The adapter understands the four
/// Obsidian surface features the bridge round-trips:
///
/// - **YAML frontmatter** (`--- … ---` at the top of the file) → the
///   `frontmatter` map. A flat `key: value` reader; nested YAML is not
///   an Obsidian frontmatter idiom and is out of scope.
/// - **Wikilinks** `[[Target]]` / `[[Target|Alias]]` → `links`.
/// - **Tags** `#tag` (inline, not the `# heading` form) → `tags`.
/// - **Folder path** → `originalPath` and `stableSourceKey`.
///
/// ## OKF compatibility (default mode: `pureObsidianLinks = false`)
///
/// By default the adapter emits **OKF v0.1-compatible** output that is
/// ALSO readable by Obsidian. Specifically:
///
/// - A `type:` frontmatter key (OKF's only required field) is emitted on
///   every note, derived from `NoteIR.kind`:
///   `"note"→"Note"`, `"fact"→"Fact"`, `"journal"→"Journal"`, else
///   the kind string with its first character uppercased.
/// - Relationship links are rendered as **standard markdown** `[alias](relpath.md)`
///   instead of wikilinks, so OKF consumers that do not understand `[[ ]]`
///   syntax still see valid hyperlinks.
/// - A `tags: [a, b, c]` frontmatter key is emitted in addition to any
///   inline `#tag` tokens already in the body — OKF consumers read the
///   frontmatter list; Obsidian reads both.
/// - One `index.md` per folder is written, listing child notes as
///   standard-markdown links (OKF progressive-disclosure navigation).
///   `index.md` and `log.md` files are **skipped** during read so they
///   never import as spurious notes.
///
/// ## Pure-Obsidian mode (`pureObsidianLinks = true`)
///
/// When `pureObsidianLinks` is `true` the adapter emits literal
/// `[[Target]]` / `[[Target|Alias]]` wikilinks.
/// The `type:` and frontmatter `tags:` keys are still emitted — they are
/// harmless to Obsidian and required for OKF. Only the link rendering
/// form changes.
///
/// ## Round-trip contract
///
/// Partial round-trip for represented fields: `links`, `tags`, and frontmatter
/// keys that survive re-read are preserved. The OKF `type:` key is written on
/// export but is not rehydrated into `NoteIR.kind` on import — it is preserved
/// in the frontmatter map only. Standard-md links in the body are parsed back
/// into `links` on re-read in default mode; wikilinks are parsed back in
/// pure-Obsidian mode.
public struct ObsidianAdapter: VaultAdapter {

    /// When `false` (default), the adapter writes OKF-compatible output:
    /// standard markdown links `[alias](relpath.md)` for relationships,
    /// a `type:` frontmatter key, and a frontmatter `tags:` array.
    ///
    /// When `true`, the adapter writes literal Obsidian wikilinks
    /// `[[Target]]` / `[[Target|Alias]]`. `type:` and
    /// frontmatter `tags:` are still emitted in both modes.
    public let pureObsidianLinks: Bool

    /// Default constructor: OKF-compatible mode (`pureObsidianLinks = false`).
    public init() {
        self.pureObsidianLinks = false
    }

    /// Designated constructor for callers that need explicit link-mode control.
    ///
    /// - Parameter pureObsidianLinks: pass `true` to emit `[[wikilinks]]`;
    ///   `false` (default) for OKF-compatible standard-md links.
    public init(pureObsidianLinks: Bool) {
        self.pureObsidianLinks = pureObsidianLinks
    }
}
