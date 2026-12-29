#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarnessStep {
    Settings,
    Hook,
    ClaudeMd,
}
