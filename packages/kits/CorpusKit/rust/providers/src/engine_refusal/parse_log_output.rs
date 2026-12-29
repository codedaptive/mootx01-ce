#[cfg(unix)]
pub(super) fn parse_log_output(bytes: &[u8], token: &str) -> Result<Vec<String>, String> {
    let lines: Vec<String> = String::from_utf8_lossy(bytes).lines().map(str::to_string).collect();
    if !lines.iter().any(|line| line.contains(token)) {
        return Err("the canary written to the process log did not read back".into());
    }
    Ok(lines.into_iter().filter(|line| !line.contains(token)).collect())
}
