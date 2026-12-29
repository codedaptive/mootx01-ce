#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ManifestPreferenceFoldReport {
    pub found: Vec<String>,
    pub copied: Vec<String>,
}
