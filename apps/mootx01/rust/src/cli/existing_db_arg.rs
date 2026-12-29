//! `ExistingDbArg`: the `install --reuse-db` / `--replace-db` disposition.

/// Explicit disposition of a pre-existing estate database at install time
/// (`--reuse-db` / `--replace-db`); the two are mutually exclusive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExistingDbArg {
    Reuse,
    Replace,
}
