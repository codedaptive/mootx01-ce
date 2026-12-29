//! commands/required_models/edition.rs — the edition a binary was built as, and its model repository.

/// The edition a binary was built as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edition {
    Community,
    Enterprise,
}

impl Edition {
    /// This build's edition, recorded by `build.rs` from the edition boundary:
    /// a tree carrying the Enterprise-only `packages/apple/MootFoundationModelsKit`
    /// package (listed as Enterprise-only by the edition boundary) builds as
    /// Enterprise; any other tree, including a build outside the repository,
    /// as Community.
    pub fn current() -> Edition {
        if env!("MOOTX01_BUILD_EDITION") == "enterprise" { Edition::Enterprise } else { Edition::Community }
    }

    /// The repository this edition publishes its model releases on, the one
    /// its install scripts fetch from.
    pub fn models_repository(self) -> &'static str {
        match self {
            Edition::Community => "codedaptive/mootx01-ce",
            Edition::Enterprise => "codedaptive/mootx01-ee",
        }
    }
}
