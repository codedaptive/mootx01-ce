use fact_extraction_kit::*;
use serde_json::{json, Value};

pub(super) fn grouping_spec()->FactExtractorModelSpec {
    FactExtractorModelSpec {provider_id:"fixture".into(),model_id:"tiny".into(),model_version:"fixture".into(),
        schema_version:"typed-kgfacts-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,
        maximum_input_characters:12000,maximum_facts_per_source:16}
}
pub(super) fn grouped_request()->ShapedFactRequest {
    let source="Jack's birthday is June 20. Jacke works at Acme.";
    let mut r=ShapedFactRequest::new(FactExtractionRequest {source_id:"grouped".into(),source_digest:"fixture-digest".into(),source_text:source.into(),
        eligible_source_spans:vec![FactSourceSpan {start:0,end:source.chars().count(),start_utf8_byte:0,end_utf8_byte:source.len()}],maximum_facts:8},
        FactSourceRevision {estate_id:"fixture".into(),source_id:"grouped".into(),content_digest:"fixture-digest".into(),context_revision:"1".into()},
        Vec::new(),FactWorkBudget {maximum_input_tokens:6144,maximum_chunks:1,maximum_facts:8,deadline_unix_milliseconds:None});
    r.language_hint=Some("en".into());r
}
pub(super) fn template_keys(prompt:&str)->std::collections::BTreeSet<String> {
    let template=prompt.split_once("### Template:\n").unwrap().1.split_once("\n### Text:").unwrap().0;
    serde_json::from_str::<Value>(template).unwrap().as_object().unwrap().keys().cloned().collect()
}
pub(super) fn group_output(prompt:&str,invalid_occupation:bool,omit_preferences:bool)->Result<String,FactExtractionError> {
    if template_keys(prompt).len()>3 {return Err(FactExtractionError::NeedsSubdivision("fixture output budget".into()));}
    Ok(combined_output(prompt,invalid_occupation,omit_preferences))
}
pub(super) fn combined_output(prompt:&str,invalid_occupation:bool,omit_preferences:bool)->String {
    let mut object=template_keys(prompt).into_iter().map(|key|(key,json!([]))).collect::<serde_json::Map<_,_>>();
    if object.contains_key("birthdays") {object.insert("birthdays".into(),json!([{"person":"Jack","date":"June 20"}]));}
    if object.contains_key("employment") {object.insert("employment".into(),json!([{"person":"Jacke","employer":"Acme"}]));}
    if invalid_occupation && object.contains_key("occupations") {object.insert("occupations".into(),json!([{"person":"Jacke","occupation":"work"}]));}
    if omit_preferences {object.remove("preferences");}
    Value::Object(object).to_string()
}
