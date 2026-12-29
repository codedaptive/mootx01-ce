//! commands/required_models/outcome.rs — what one package's step did, and the line it prints.

/// What one package's step did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Unchanged { id: String },
    Installed { id: String, source: String },
    Refused { id: String, reason: String },
    ReleaseMissing { id: String, tag: String, asset: String, repository: String },
    ReleaseUnauthorized { id: String, tag: String, asset: String, repository: String },
    ReleaseCredentialsRefused { id: String, tag: String, asset: String, repository: String },
}

impl Outcome {
    /// The line the step prints; the Swift port prints the same bytes.
    pub fn line(&self) -> String {
        match self {
            Outcome::Unchanged { id } => format!("✓ {id}: already installed and verified"),
            Outcome::Installed { id, source } => format!("✓ {id}: installed from {source}"),
            Outcome::Refused { id, reason } => format!("✗ {id}: refused, {reason}"),
            Outcome::ReleaseMissing { id, tag, asset, repository } => format!(
                "✗ {id}: refused, release tag {tag} (asset {asset}) not found in {repository}; \
                 no other repository is tried (MOOTX01_REPO names another)"),
            Outcome::ReleaseUnauthorized { id, tag, asset, repository } => format!(
                "✗ {id}: refused, release tag {tag} (asset {asset}) unauthorized or missing in {repository} \
                 (private repo? log in with gh or set GH_TOKEN); no other repository is tried"),
            Outcome::ReleaseCredentialsRefused { id, tag, asset, repository } => format!(
                "✗ {id}: refused, release tag {tag} (asset {asset}) unauthorized or missing in {repository} \
                 (credentials were refused); no other repository is tried"),
        }
    }

    pub fn succeeded(&self) -> bool { matches!(self, Outcome::Unchanged { .. } | Outcome::Installed { .. }) }
}
