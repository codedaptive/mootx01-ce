//! `UsageError`: a usage error and its stderr message.

/// A usage error: carries the message printed to stderr. Exit code is
/// always `exit::USAGE` (64).
#[derive(Debug, Clone, PartialEq)]
pub struct UsageError(pub String);
