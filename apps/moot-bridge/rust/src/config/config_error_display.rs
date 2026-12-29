use super::ConfigError;
use std::fmt;

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingField(p) => write!(f, "config: missing required field {p}"),
            ConfigError::UnknownPrimary(n) => {
                write!(f, "config: primary=\"{n}\" names no configured backend")
            }
            ConfigError::Parse(e) => write!(f, "config: parse error: {e}"),
        }
    }
}
