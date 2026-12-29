pub fn user_path_kind(existing_kind: &str) -> Result<&'static str, String> {
    match existing_kind {
        "String" => Ok("String"),
        "ExpandString" | "" => Ok("ExpandString"),
        other => Err(format!(
            r"HKCU\Environment\Path is a {other} registry value, not String (REG_SZ) or ExpandString (REG_EXPAND_SZ); it was left unchanged. Make it a String or ExpandString value, then run mootx01 upgrade again."
        )),
    }
}

#[cfg(test)]
#[path = "user_path_kind_tests.rs"]
mod tests;
