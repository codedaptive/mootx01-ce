use serde::{Deserialize, Serialize};

/// A parsed Obsidian-style wikilink.
///
/// Obsidian writes links as `[[Target]]` or `[[Target|Alias]]`. The `raw`
/// field preserves the exact text between the brackets so a re-render is
/// byte-faithful; `target` and `alias` are the parsed view used by
/// `DrawerMapping` to build `.references` tunnels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WikiLink {
    /// The link target — the note name to the left of any pipe.
    pub target: String,

    /// The display alias to the right of a `|`, or `None` when the link
    /// is a bare `[[Target]]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,

    /// The exact text between the `[[` and `]]`, preserved verbatim so
    /// emission round-trips. This is the string carried into a tunnel's
    /// `label` on import.
    pub raw: String,
}
