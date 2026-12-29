use crate::compact_initialize_error;

/// Checks one `initialize` reply. It must be a JSON object with no `error` member and
/// with a `result` member. Returns the failure detail otherwise.
pub(crate) fn check_initialize_reply(reply: &str) -> Result<(), String> {
    let value: serde_json::Value =
        serde_json::from_str(reply).map_err(|_| "reply is not a JSON object".to_string())?;
    let object = value
        .as_object()
        .ok_or_else(|| "reply is not a JSON object".to_string())?;
    if let Some(token) = compact_initialize_error(reply) {
        return Err(format!("error reply: {token}"));
    }
    if !object.contains_key("result") {
        return Err("reply has no result member".to_string());
    }
    Ok(())
}
