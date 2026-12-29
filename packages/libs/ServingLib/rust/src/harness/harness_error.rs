#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HarnessError {
    Io { path: String, message: String },
    InvalidCaseFile { file: String, reason: String },
    NoCases,
}
