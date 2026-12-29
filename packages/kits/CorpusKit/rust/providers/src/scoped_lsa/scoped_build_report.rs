//! `ScopedBuildReport`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedBuildReport {
    pub requested: usize,
    pub covered: usize,
    pub old_generation: Option<String>,
    pub new_generation: Option<String>,
    pub completed: bool,
    pub reason: Option<String>,
}
