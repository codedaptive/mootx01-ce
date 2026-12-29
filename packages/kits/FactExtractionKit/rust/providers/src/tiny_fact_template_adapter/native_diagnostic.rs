use fact_extraction_kit::ShapedFactRequest;

/// Explicit experiment diagnostics; never enabled by ordinary product defaults.
pub(crate) fn native_diagnostic(request:&ShapedFactRequest,raw:&str) {
    if std::env::var("MOOT_NATIVE_FACT_DIAGNOSTICS").as_deref()!=Ok("1") {return;}
    let clipped:String=raw.chars().take(32_768).collect();
    eprintln!("NATIVE_FACT_DIAGNOSTIC {}",serde_json::json!({"sourceId":request.request.source_id,
        "sourceDigest":request.request.source_digest,"shapeIds":request.shape_ids,"templateIds":request.template_ids,
        "sourceSpans":request.request.eligible_source_spans,"rawOutput":clipped,
        "rawOutputClipped":raw.chars().count()>32_768}));
}
