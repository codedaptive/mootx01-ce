/// True when an absolute tool-call path targets the Claude Code project-memory
/// directory (`…/.claude/projects/<slug>/memory/<file>`).
///
/// Windows backslashes are normalized to forward slashes before matching.
pub fn is_harness_memory_path(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    if !normalized.contains("/.claude/projects/") {
        return false;
    }
    // After `.claude/projects/`, the second path segment must be `memory`.
    let after = match normalized.split("/.claude/projects/").nth(1) {
        Some(a) => a,
        None => return false,
    };
    let parts: Vec<&str> = after.splitn(3, '/').collect();
    // parts[0] = <slug>, parts[1] = "memory", parts[2] = <filename>
    parts.len() >= 2 && parts[1] == "memory"
}
