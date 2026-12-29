//! `ModeDeclaration`: a parsed `mode` argument string.

/// A parsed mode declaration from the `mode` argument string.
///
/// The grammar is: `"ModeName"` (bare) or `"ModeName=Variant"`.
///
/// Parse is always successful (fail-open): unrecognized names and unrecognized
/// variants produce a `ModeDeclaration` with `recognized_mode == None` /
/// `recognized_recall_variant == None`, and `unknown_hint` returns the advisory text.
#[derive(Debug, Clone)]
pub struct ModeDeclaration {
    /// The mode name as supplied by the caller (not normalized).
    pub mode_name: String,
    /// The variant string (the part after `=`), if present in the declaration.
    pub variant: Option<String>,
}
