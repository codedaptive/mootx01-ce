// grant_scope.rs — GrantScope, the granularity a grant exposes, and its signing token.

use uuid::Uuid;

/// Granularity that a grant exposes, per §6 scope axis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantScope {
    /// The entire estate (all wings, all rooms).
    WholeEstate,
    /// One named wing.
    Wing(String),
    /// One named room.
    Room(String),
    /// A lattice sub-tree rooted at `udc_code`.
    LatticeSubtree { udc_code: String },
    /// A single row identified by UUID.
    SingleRow(Uuid),
}

impl GrantScope {
    /// Deterministic token for the signing payload. Covered by the signature; the format is fixed.
    pub fn signing_token(&self) -> String {
        match self {
            GrantScope::WholeEstate => "estate".to_string(),
            GrantScope::Wing(name) => format!("wing:{name}"),
            GrantScope::Room(name) => format!("room:{name}"),
            GrantScope::LatticeSubtree { udc_code } => format!("lattice:{udc_code}"),
            GrantScope::SingleRow(id) => format!("row:{}", id.to_string().to_uppercase()),
        }
    }
}
