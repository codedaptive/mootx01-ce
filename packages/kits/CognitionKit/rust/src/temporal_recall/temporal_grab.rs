//! The temporal candidate-grab arm.

/// Candidate-grab arm (ruling Q1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemporalGrab {
    /// Lexical coarse grab only.
    Pool,
    /// Lexical grab UNIONED with a date-indexed store fetch.
    Dated,
}

impl TemporalGrab {
    pub fn parse(s: Option<&str>) -> Result<Self, String> {
        match s.unwrap_or("pool") {
            "pool" => Ok(Self::Pool),
            "dated" => Ok(Self::Dated),
            other => Err(format!("grab must be 'pool' or 'dated'; got '{other}'")),
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pool => "pool",
            Self::Dated => "dated",
        }
    }
}
