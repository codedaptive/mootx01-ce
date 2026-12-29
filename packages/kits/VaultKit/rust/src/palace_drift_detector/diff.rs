use super::{PalaceDriftFinding, PalaceExpectedTool, PalaceLiveTool};

/// Diff the live tools against an expected manifest. Returns every finding in a
/// deterministic order (manifest order, then arg name). An empty result means
/// the live surface satisfies the pump's assumptions.
pub fn diff(live: &[PalaceLiveTool], expected: &[PalaceExpectedTool]) -> Vec<PalaceDriftFinding> {
    let mut findings = Vec::new();
    for tool in expected {
        let live_tool = match live.iter().find(|t| t.name == tool.name) {
            Some(t) => t,
            None => {
                findings.push(PalaceDriftFinding::ToolMissing {
                    name: tool.name.clone(),
                });
                continue;
            }
        };
        // A required arg the pump depends on must still be required. BTreeSet
        // iterates in sorted order, so findings are deterministic.
        for arg in &tool.required_args {
            if !live_tool.required_args.contains(arg) {
                findings.push(PalaceDriftFinding::RequiredArgRemoved {
                    tool: tool.name.clone(),
                    arg: arg.clone(),
                });
            }
        }
        // A live required arg the pump cannot supply is breaking.
        for arg in &live_tool.required_args {
            if !tool.supplied_args.contains(arg) {
                findings.push(PalaceDriftFinding::NewRequiredArgUnsupplied {
                    tool: tool.name.clone(),
                    arg: arg.clone(),
                });
            }
        }
    }
    findings
}
