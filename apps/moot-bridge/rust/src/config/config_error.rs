/// Errors surfaced while loading or validating a bridge config.
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    /// A required field was absent. Carries the dotted path (e.g. `verbMap.write`).
    MissingField(String),
    /// `primary` named no configured backend.
    UnknownPrimary(String),
    /// The config file could not be read or parsed.
    Parse(String),
}
