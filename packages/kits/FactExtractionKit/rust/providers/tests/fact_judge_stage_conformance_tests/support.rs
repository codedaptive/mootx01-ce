use fact_extraction_kit::*;
use fact_extraction_kit_providers::fact_judge_package::{JUDGE_MANIFEST_NAME, STUB_JUDGE_TABLE_NAME};
use fact_extraction_kit_providers::SelectedTinyFactExtractor;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

pub(super) fn vector() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance/fact_judge_stage_v2.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}
pub(super) fn digest() -> String {
    vector()["library_digest"].as_str().unwrap().into()
}
pub(super) fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn library() -> FactTemplateLibrary {
    let definitions = vector()["templates"]
        .as_object()
        .unwrap()
        .values()
        .map(|t| serde_json::from_value(t.clone()).unwrap())
        .collect();
    FactTemplateLibrary::new(definitions, digest()).unwrap()
}

/// Builds a package directory by the vector's rules for `case`.
pub(super) fn package(case: &Value) -> PathBuf {
    let v = vector();
    let root = std::env::temp_dir().join(format!("fact-judge-{}", uuid()));
    std::fs::create_dir_all(&root).unwrap();
    let write = |relative: &str, bytes: &[u8]| {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    let mut hashes = Map::new();
    let table = serde_json::to_vec(case.get("table").unwrap_or(&v["stub_table"])).unwrap();
    write(STUB_JUDGE_TABLE_NAME, &table);
    hashes.insert(STUB_JUDGE_TABLE_NAME.into(), sha(&table).into());
    for (path, text) in case.get("files").and_then(Value::as_object).cloned().unwrap_or_default() {
        let text = text.as_str().unwrap();
        write(&path, text.as_bytes());
        hashes.insert(path, sha(text.as_bytes()).into());
    }
    for (path, hash) in case.get("files_sha256").and_then(Value::as_object).cloned().unwrap_or_default() {
        hashes.insert(path, hash);
    }
    for (path, text) in case.get("unlisted_files").and_then(Value::as_object).cloned().unwrap_or_default() {
        write(&path, text.as_str().unwrap().as_bytes());
    }
    let mut manifest = v["base_manifest"].as_object().unwrap().clone();
    manifest.insert("files_sha256".into(), Value::Object(hashes));
    for (key, value) in case.get("manifest").and_then(Value::as_object).cloned().unwrap_or_default() {
        manifest.insert(key, value);
    }
    for key in case.get("remove").and_then(Value::as_array).cloned().unwrap_or_default() {
        manifest.remove(key.as_str().unwrap());
    }
    write(JUDGE_MANIFEST_NAME, &serde_json::to_vec(&manifest).unwrap());
    root
}
fn uuid() -> String {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    format!("{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst))
}

pub(super) struct Span {
    pub(super) text: String,
    pub(super) templates: Vec<String>,
    pub(super) raw: String,
}
fn spans() -> Vec<Span> {
    vector()["spans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| Span {
            text: s["text"].as_str().unwrap().into(),
            templates: s["templates"].as_array().unwrap().iter().map(|t| t.as_str().unwrap().into()).collect(),
            raw: s["raw_output"].as_str().unwrap().into(),
        })
        .collect()
}

/// Routes each span to its vector templates.
struct Selector {
    spans: Vec<Span>,
    templates: Vec<String>,
}
impl FactSpanListSelector for Selector {
    fn split(&self, _: &str, _: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        let mut start = 0;
        Ok(self
            .spans
            .iter()
            .map(|s| {
                let end = start + s.text.chars().count();
                let span = FactTemplateSourceSpan { text: s.text.clone(), start_scalar: start, end_scalar: end };
                start = end;
                span
            })
            .collect())
    }
    fn find(&self, text: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        let chosen = &self.spans.iter().find(|s| s.text == text).unwrap().templates;
        Ok(ordered_findings(
            self.templates
                .iter()
                .filter(|t| chosen.contains(t))
                .map(|t| FactTemplateFinding { template: t.clone(), variant: None, confidence: 1.0 })
                .collect(),
        ))
    }
}

pub(super) fn extractor(judge: Option<Arc<dyn FactJudge>>) -> SelectedTinyFactExtractor {
    extractor_over(judge, spans, Arc::new(AtomicUsize::new(0)))
}

/// An extractor over the spans `spans` builds, counting Tiny generations.
pub(super) fn extractor_over(judge: Option<Arc<dyn FactJudge>>, spans: fn() -> Vec<Span>, calls: Arc<AtomicUsize>) -> SelectedTinyFactExtractor {
    let library = library();
    let answers = spans();
    let selector = Selector { spans: spans(), templates: library.templates.keys().cloned().collect() };
    let extractor = SelectedTinyFactExtractor::new(
        FactExtractorModelSpec {
            provider_id: "test".into(),
            model_id: "tiny".into(),
            model_version: "1".into(),
            schema_version: "1".into(),
            extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: 10_000,
            maximum_facts_per_source: 16,
        },
        None,
        library,
        Arc::new(selector),
        // One call per list entry: the span is the prompt's text section, and the
        // answer is that span's output for the template whose key the prompt asks for.
        Arc::new(move |prompt: &str, _: &FactWorkBudget| {
            calls.fetch_add(1, Ordering::SeqCst);
            let span = answers
                .iter()
                .find(|s| prompt.starts_with(&format!("<|input|>\n### Text:\n{}\n\n### Template:\n", s.text)))
                .unwrap();
            let outputs: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&span.raw).unwrap();
            let (key, rows) = outputs.iter().find(|(key, _)| prompt.contains(&format!("\n    \"{key}\": [\n"))).unwrap();
            Ok(serde_json::json!({ key: rows }).to_string())
        }),
    );
    match judge {
        Some(judge) => extractor.with_judge(judge, None),
        None => extractor,
    }
}

pub(super) fn request() -> ShapedFactRequest {
    request_over(vector()["source"].as_str().unwrap().to_owned())
}
pub(super) fn request_over(text: String) -> ShapedFactRequest {
    ShapedFactRequest::new(
        FactExtractionRequest {
            source_id: "source".into(),
            source_digest: "digest".into(),
            eligible_source_spans: vec![FactSourceSpan {
                start: 0,
                end: text.chars().count(),
                start_utf8_byte: 0,
                end_utf8_byte: text.len(),
            }],
            source_text: text,
            maximum_facts: 8,
        },
        FactSourceRevision {
            estate_id: "estate".into(),
            source_id: "source".into(),
            content_digest: "digest".into(),
            context_revision: String::new(),
        },
        vec![],
        FactWorkBudget { maximum_input_tokens: 6144, maximum_chunks: 8, maximum_facts: 8, deadline_unix_milliseconds: None },
    )
}
