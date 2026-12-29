use crate::bridge::BridgeServer;

impl BridgeServer {
    /// Cap in Unicode scalars; within the receiver's 120-cluster limit.
    pub const DERIVED_SUBJECT_LIMIT: usize = 120;
    /// The subject the bridge derives for a write tool that requires one: the
    /// content's first non-empty line, whitespace-trimmed, cut to the limit; empty
    /// content yields "memory".
    pub fn derived_subject(content: &str) -> String {
        let first_line = content
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("memory");
        first_line.chars().take(Self::DERIVED_SUBJECT_LIMIT).collect()
    }
}
