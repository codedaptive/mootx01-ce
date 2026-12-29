use super::block::Block;
use super::default_kind::default_kind;
use super::note::NoteIR;
use super::occurred_at::OccurredAt;
use super::source_ref::SourceRef;
use super::wiki_link::WikiLink;

impl NoteIR {
    pub fn new(
        stable_source_key: impl Into<String>,
        body: Vec<Block>,
        frontmatter: std::collections::HashMap<String, String>,
        links: Vec<WikiLink>,
        tags: Vec<String>,
        original_path: impl Into<String>,
        origin_date: Option<OccurredAt>,
        source: Option<SourceRef>,
    ) -> Self {
        Self::with_moot_id(stable_source_key, body, frontmatter, links, tags, original_path, origin_date, source, None)
    }

    /// Construct a `NoteIR` with an explicit `moot_id`. Used by
    /// `ObsidianAdapter::to_ir` when the frontmatter carries `moot_id` and by
    /// `DrawerMapping::note_ir_from` on export.
    pub fn with_moot_id(
        stable_source_key: impl Into<String>,
        body: Vec<Block>,
        frontmatter: std::collections::HashMap<String, String>,
        links: Vec<WikiLink>,
        tags: Vec<String>,
        original_path: impl Into<String>,
        origin_date: Option<OccurredAt>,
        source: Option<SourceRef>,
        moot_id: Option<uuid::Uuid>,
    ) -> Self {
        Self {
            stable_source_key: stable_source_key.into(),
            body,
            frontmatter,
            links,
            tags,
            original_path: original_path.into(),
            origin_date,
            source,
            moot_id,
            // Full-fidelity fields start at their documented defaults;
            // producers that carry them set the fields directly. Constructor
            // arity is deliberately unchanged so existing call sites compile
            // unmodified.
            facts: Vec::new(),
            path_components: Vec::new(),
            scope: std::collections::BTreeMap::new(),
            kind: default_kind(),
        }
    }

    /// The note body flattened to a single string — blocks joined in order
    /// with newlines. This is the verbatim content `DrawerMapping` files
    /// into a drawer's `content` field (and what export splits back out).
    pub fn flattened_body(&self) -> String {
        self.body.iter().map(|b| b.text.as_str()).collect::<Vec<_>>().join("\n")
    }
}
