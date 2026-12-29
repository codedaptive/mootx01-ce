//! `V2VaultCandidate`: one reconcile candidate note.

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2VaultCandidate { pub stable_source_key: String, pub vault_path: String, pub sha256: String }
