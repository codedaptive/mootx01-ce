use super::super::*;
use fact_extraction_kit::{FactExtractionError, TemplateAdapterLoad, TemplateAdapterLoader, TemplateAdapterPick, TemplateAdapterRow, TemplateAdapterTable};
use model_runtime_kit::{LoraAdapterBoundRequest, ResidentAdapterChoice};
use std::sync::{Arc, Mutex};
use tokenizers::{models::wordlevel::WordLevel, pre_tokenizers::whitespace::WhitespaceSplit, Tokenizer};

#[derive(Clone, Debug)]
pub(super) struct Call {
    pub(super) kind: &'static str,
    pub(super) request: LoraAdapterBoundRequest,
    pub(super) adapter: ResidentAdapterChoice,
    pub(super) ids: Vec<i32>,
    pub(super) mask: Vec<i32>,
    pub(super) position: i32,
}

pub(super) struct Runner {
    calls: Arc<Mutex<Vec<Call>>>,
    fail_decode: Arc<Mutex<Option<FactExtractionError>>>,
}

impl ResidentStepRunner for Runner {
    fn kv_max(&self) -> usize { 16 }
    fn prefill_tokens(&self) -> usize { 4 }
    fn prefill(&mut self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, ids: &[i32], mask: &[i32], position: i32) -> Result<Vec<f32>, FactExtractionError> {
        self.record(Call { kind: "prefill", request: request.clone(), adapter, ids: ids.to_vec(), mask: mask.to_vec(), position })
    }
    fn decode(&mut self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, token: i32, mask: &[i32], cache_pos: i32) -> Result<Vec<f32>, FactExtractionError> {
        let result = self.record(Call { kind: "decode", request: request.clone(), adapter, ids: vec![token], mask: mask.to_vec(), position: cache_pos });
        if let Some(error) = self.fail_decode.lock().unwrap().take() {
            return Err(error);
        }
        result
    }
}

impl Runner {
    fn record(&self, call: Call) -> Result<Vec<f32>, FactExtractionError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push(call);
        let mut logits = vec![0.0; 7];
        logits[if calls.len() % 2 == 1 { 5 } else { 6 }] = 1.0;
        Ok(logits)
    }
}

struct Loader(bool);
impl TemplateAdapterLoader for Loader {
    fn load(&self, _: &str) -> TemplateAdapterLoad {
        if self.0 { TemplateAdapterLoad::Loaded } else { TemplateAdapterLoad::NotInstalled }
    }
}

pub(super) fn engine(installed: bool) -> (ResidentTinyEngine<Runner>, Arc<Mutex<Vec<Call>>>, Arc<Mutex<Option<FactExtractionError>>>) {
    let vocabulary = [("[UNK]", 0), ("a", 1), ("b", 2), ("c", 3), ("d", 4), ("{", 5), ("\"x\":1}", 6)]
        .into_iter().map(|(word, id)| (word.to_string(), id)).collect();
    let model = WordLevel::builder().vocab(vocabulary).unk_token("[UNK]".into()).build().unwrap();
    let mut tokenizer = Tokenizer::new(model);
    tokenizer.with_pre_tokenizer(Some(WhitespaceSplit));
    let mut rows: Vec<_> = [("contact", "contact-v1"), ("other", "other-v1"), ("zero", "zero")].into_iter().map(|(template, adapter)| TemplateAdapterRow {
        template: template.into(), adapter_id: Some(adapter.into()), pick: TemplateAdapterPick::Measured,
    }).collect();
    rows.push(TemplateAdapterRow { template: "plain".into(), adapter_id: None, pick: TemplateAdapterPick::Base });
    let calls = Arc::new(Mutex::new(Vec::new()));
    let fail_decode = Arc::new(Mutex::new(None));
    (ResidentTinyEngine::new(Runner { calls: Arc::clone(&calls), fail_decode: Arc::clone(&fail_decode) }, tokenizer, 2,
        TemplateAdapterTable::new(rows).unwrap(), Box::new(Loader(installed))), calls, fail_decode)
}
