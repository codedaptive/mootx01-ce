//! The temporal window mode.

/// Window mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemporalWindowMode {
    /// Boost: in-window candidates rank first, everything retained.
    Loose,
    /// Hard filter: in-window candidates only.
    Tight,
}

impl TemporalWindowMode {
    pub fn parse(s: Option<&str>) -> Result<Self, String> {
        match s.unwrap_or("loose") {
            "loose" => Ok(Self::Loose),
            "tight" => Ok(Self::Tight),
            other => Err(format!("window must be 'loose' or 'tight'; got '{other}'")),
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Loose => "loose",
            Self::Tight => "tight",
        }
    }
}
