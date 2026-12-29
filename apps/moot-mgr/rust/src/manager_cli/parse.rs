use super::ManagerCommand;

/// Parse `arguments` (excluding the program name) into a `ManagerCommand`.
/// Returns `None` if the arguments are not a recognised command (the caller
/// prints usage and exits non-zero).
pub fn parse(arguments: &[String]) -> Option<ManagerCommand> {
    let first = match arguments.first() {
        // A bare invocation is informational — show help.
        None => return Some(ManagerCommand::Help),
        Some(f) => f.as_str(),
    };
    match first {
        "help" | "--help" | "-h" => Some(ManagerCommand::Help),
        "status" => Some(ManagerCommand::Status),
        "serve" => Some(ManagerCommand::Serve),
        "monitoring" => {
            // Second token selects the monitoring action.
            match arguments.get(1).map(|s| s.as_str()) {
                Some("on") => Some(ManagerCommand::MonitoringOn),
                Some("off") => Some(ManagerCommand::MonitoringOff),
                Some("status") => Some(ManagerCommand::MonitoringStatus),
                _ => None,
            }
        }
        "retention" => {
            if arguments.get(1).map(|s| s.as_str()) == Some("run") {
                Some(ManagerCommand::RetentionRun)
            } else {
                None
            }
        }
        _ => None,
    }
}
