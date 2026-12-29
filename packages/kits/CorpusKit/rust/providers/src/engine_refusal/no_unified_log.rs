pub(super) fn no_unified_log(token: &str) -> Result<Vec<String>, String> {
    eprintln!("engine_refusal: canary {token} (no unified log on this platform; the log reads as unreadable)");
    Err("this platform has no unified log, so the canary cannot read back".into())
}
