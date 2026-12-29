/// Whether the recorded job was a vault import or a vault export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultJobKind {
    Import,
    Export,
}
