#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KGFactIdentityBackfillReport {
    pub scanned: usize,
    pub local_drawer_ids: usize,
    pub inheritance_applied: usize,
    pub host_identities: usize,
    pub foreign_palace_keys: usize,
    pub triple_ids: usize,
    pub unclassified: usize,
}
