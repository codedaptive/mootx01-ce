#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelCompiledEntry {
    InPlace,
    Missing,
    Unreadable,
    None,
}
