//! The recall-hydration representation selector and its wire spellings.

/// Which representation of a drawer's text hydrates into a recall result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HydrationRepresentation {
    /// The verbatim `content` column (the default).
    Content,
    /// The inline distilled rendering of `content`.
    Distilled,
    /// `content` passed through the token-compaction transform at read.
    ContentTokenized,
    /// The inline distilled rendering passed through the token-compaction
    /// transform at read.
    DistilledTokenized,
}

impl HydrationRepresentation {
    /// Parse the wire spelling.
    pub fn from_wire(name: &str) -> Option<Self> {
        match name {
            "content" => Some(Self::Content),
            "distilled" => Some(Self::Distilled),
            "content_tokenized" => Some(Self::ContentTokenized),
            "distilled_tokenized" => Some(Self::DistilledTokenized),
            _ => None,
        }
    }
}
