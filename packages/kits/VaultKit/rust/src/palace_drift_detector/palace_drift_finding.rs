/// A single drift finding — what changed, named precisely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PalaceDriftFinding {
    /// An expected tool is absent from the live surface (renamed/removed).
    ToolMissing { name: String },
    /// An arg the pump treats as required is no longer required live.
    RequiredArgRemoved { tool: String, arg: String },
    /// The live schema requires an arg the pump does not supply.
    NewRequiredArgUnsupplied { tool: String, arg: String },
}

impl std::fmt::Display for PalaceDriftFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PalaceDriftFinding::ToolMissing { name } => write!(
                f,
                "tool '{name}' is missing from the live MemPalace surface (renamed or removed)"
            ),
            PalaceDriftFinding::RequiredArgRemoved { tool, arg } => write!(
                f,
                "tool '{tool}' no longer requires '{arg}' that the pump depends on"
            ),
            PalaceDriftFinding::NewRequiredArgUnsupplied { tool, arg } => write!(
                f,
                "tool '{tool}' now requires '{arg}', which the pump does not supply"
            ),
        }
    }
}
