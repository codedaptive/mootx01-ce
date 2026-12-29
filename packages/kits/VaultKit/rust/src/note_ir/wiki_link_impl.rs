use super::wiki_link::WikiLink;

impl WikiLink {
    pub fn new(target: impl Into<String>, alias: Option<String>, raw: impl Into<String>) -> Self {
        Self { target: target.into(), alias, raw: raw.into() }
    }
}
