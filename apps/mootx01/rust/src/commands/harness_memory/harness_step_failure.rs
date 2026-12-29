use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarnessStepFailure {
    pub path: String,
    pub reason: String,
    pub settings_restored: bool,
    pub hook_removed: bool,
}

impl fmt::Display for HarnessStepFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)
    }
}
