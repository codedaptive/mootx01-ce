//! `ObsidianAdapter` and its constructors; named `adapter.rs`, not `obsidian_adapter.rs`, so the folder module does not repeat its own name (clippy `module_inception`).

/// The first `VaultAdapter`: Obsidian-flavoured Markdown ⇄ `NoteIR`.
///
/// Default mode (`pure_obsidian_links = false`) emits OKF v0.1-compatible
/// output. Pass `pure_obsidian_links: true` for legacy wikilink output.
#[derive(Debug, Clone)]
pub struct ObsidianAdapter {
    /// When `false` (default), emit OKF-compatible standard-md links and inject
    /// the OKF `type:` and frontmatter `tags:` keys.
    /// When `true`, emit `[[wikilinks]]` (legacy behaviour). `type:` and
    /// `tags:` are still emitted in both modes.
    pub pure_obsidian_links: bool,
}

impl ObsidianAdapter {
    /// Default constructor: OKF-compatible mode (`pure_obsidian_links = false`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Explicit constructor for callers that need link-mode control.
    ///
    /// - `pure_obsidian_links = true`: emit `[[wikilinks]]` (legacy behaviour).
    /// - `pure_obsidian_links = false` (default): emit standard-md links.
    pub fn with_options(pure_obsidian_links: bool) -> Self {
        Self { pure_obsidian_links }
    }
}
