use std::collections::BTreeSet;

/// One tool the pump depends on, with the argument facts a faithful call
/// requires.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalaceExpectedTool {
    /// The MCP tool name.
    pub name: String,
    /// The arguments the pump treats as required (removal is breaking drift).
    pub required_args: BTreeSet<String>,
    /// Every argument the pump can supply (a live required arg outside this
    /// set is breaking drift).
    pub supplied_args: BTreeSet<String>,
}
