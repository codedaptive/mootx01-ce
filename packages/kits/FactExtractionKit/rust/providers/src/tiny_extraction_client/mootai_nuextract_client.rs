use std::sync::atomic::AtomicBool;
use std::time::Duration;

use fact_extraction_kit::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractorModelSpec, FactWorkBudget,
};
use model_runtime_kit::mootai_child::{exchange_timeout, MootAIChild};
use model_runtime_kit::now_millis;
use model_runtime_kit::protocol::{MootAIPayload, WorkerRequest, WorkerResponse};

use crate::extractor_model::EXTRACTOR_MODEL;
use crate::nuextract_config::NuExtractWorkerConfig;
use crate::tiny_payload::ShapedPromptRequest;
use super::into_extraction_error;

/// The Tiny extractor in the process's mootai child: this client builds the
/// requests and reads the answers; the child hosts the engine (its worker
/// options, `MootAIHosting::worker_arguments`, set on every request) and owns
/// its memory. Swift twin: `CoreAINuExtractFactExtractor` over `MootAIChild`.
pub struct MootAINuExtractClient {
    child: MootAIChild,
    config: NuExtractWorkerConfig,
    pub(super) spec: FactExtractorModelSpec,
    request_timeout: Duration,
}

impl MootAINuExtractClient {
    /// The Tiny of `config` in `child`, a request that states no deadline
    /// bounded by 60 s.
    pub fn new(child: MootAIChild, config: NuExtractWorkerConfig) -> Result<Self, FactExtractionError> {
        Self::with_request_timeout(child, config, Duration::from_secs(60))
    }

    pub fn with_request_timeout(child: MootAIChild, config: NuExtractWorkerConfig, request_timeout: Duration)
        -> Result<Self, FactExtractionError> {
        if request_timeout.is_zero() {
            return Err(FactExtractionError::InvalidRequest("request timeout must be positive".into()));
        }
        config.validate_engine()?;
        let spec = config.spec();
        Ok(Self { child, config, spec, request_timeout })
    }

    /// The number of mootai children started so far: each one loads the
    /// engine afresh, so the runtime re-verifies the package after a new one.
    pub fn launches(&self) -> u64 { self.child.child_launches() }

    /// The child's resident bytes, when this extractor is the child's first
    /// memory owner. Returns at once: `None` also while the child's state or
    /// the child itself is held by another thread.
    pub fn resident_bytes(&self) -> Option<i64> { self.child.resident_bytes(EXTRACTOR_MODEL) }

    /// Stop hosting the extractor (only while the hosting is this
    /// configuration's): the child drops it at its next start, and a child
    /// left hosting nothing exits. Called by the runtime only after its last
    /// request releases the package.
    pub fn shutdown(&self) {
        let arguments = self.config.worker_arguments();
        self.child.host(|hosting| if hosting.worker_arguments.as_ref() == Some(&arguments) {
            hosting.worker_arguments = None;
        });
        self.child.remove_memory_owner(EXTRACTOR_MODEL);
        self.child.stop_if_unused();
    }

    /// Run an exact shaped template in the child, its whole budget sent; the
    /// watchdog follows the budget's deadline (`exchange_timeout`).
    pub fn generate_raw(&self, prompt: &str, budget: &FactWorkBudget, cancelled: &AtomicBool) -> Result<String, FactExtractionError> {
        if prompt.is_empty() || budget.maximum_input_tokens == 0 || budget.maximum_chunks == 0 || budget.maximum_facts == 0 {
            return Err(FactExtractionError::InvalidRequest("shaped prompt or work bound is empty".into()));
        }
        let shaped = MootAIPayload::encoding(&ShapedPromptRequest { prompt: prompt.into(),
            maximum_input_tokens: budget.maximum_input_tokens, maximum_chunks: budget.maximum_chunks,
            maximum_facts: budget.maximum_facts, deadline_unix_milliseconds: budget.deadline_unix_milliseconds })
            .map_err(FactExtractionError::InvalidRequest)?;
        let timeout = exchange_timeout(budget.deadline_unix_milliseconds, self.request_timeout, now_millis());
        let response = self.send(timeout, &|id| WorkerRequest { shaped_prompt: Some(shaped.clone()), ..WorkerRequest::empty(id) },
            cancelled)?;
        match (response.raw_output, response.result) {
            (Some(raw), None) => Ok(raw),
            _ => Err(FactExtractionError::MalformedResponse("mootai returned an invalid raw-output envelope".into())),
        }
    }

    /// Extract `request` in the child; `cancelled` stops the caller waiting.
    pub fn extract_cancellable(&self, request: &FactExtractionRequest, cancelled: &AtomicBool)
        -> Result<FactExtractionResponse, FactExtractionError> {
        if request.maximum_facts == 0 || request.maximum_facts > self.spec.maximum_facts_per_source
            || request.source_text.chars().count() > self.spec.maximum_input_characters {
            return Err(FactExtractionError::InvalidRequest("request exceeds the configured NuExtract recipe".into()));
        }
        let extraction = MootAIPayload::encoding(request).map_err(FactExtractionError::InvalidRequest)?;
        let response = self.send(self.request_timeout,
            &|id| WorkerRequest { extraction: Some(extraction.clone()), ..WorkerRequest::empty(id) }, cancelled)?;
        let malformed = || FactExtractionError::MalformedResponse("mootai returned an invalid result/error envelope".into());
        response.result.ok_or_else(malformed)?.decode().map_err(|_| malformed())
    }

    /// One request to the child, hosting the extractor first.
    fn send(&self, timeout: Duration, build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool)
        -> Result<WorkerResponse, FactExtractionError> {
        let arguments = self.config.worker_arguments();
        self.child.host(|hosting| hosting.worker_arguments = Some(arguments));
        self.child.add_memory_owner(EXTRACTOR_MODEL);
        self.child.exchange(Some(EXTRACTOR_MODEL), None, timeout, true, build, cancelled)
            .map(|(response, _)| response).map_err(into_extraction_error)
    }
}
