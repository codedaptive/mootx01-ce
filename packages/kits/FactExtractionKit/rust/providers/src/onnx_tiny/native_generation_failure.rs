pub(super) fn native_generation_failure(reason: &str, input_tokens: usize, output_tokens: usize, stop_token: Option<u32>,
                                        raw: &str) {
    if std::env::var("MOOT_NATIVE_FACT_DIAGNOSTICS").as_deref() != Ok("1") {
        return;
    }
    eprintln!("NATIVE_GENERATION_FAILURE {}", serde_json::json!({"reason": reason, "inputTokens": input_tokens,
        "outputTokens": output_tokens, "stopToken": stop_token, "rawOutput": raw.chars().take(32768).collect::<String>(),
        "rawOutputClipped": raw.chars().count() > 32768}));
}
