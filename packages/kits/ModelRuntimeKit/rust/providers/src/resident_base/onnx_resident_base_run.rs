use std::error::Error;
use std::sync::{Arc, Mutex};
use half::f16;
use model_runtime_kit::{
    lora_feed, now_millis, LoraAdapter, LoraAdapterBoundRequest, LoraBaseManifest, LoraRefusal,
    resolve_resident_adapter, ResidentAdapterChoice, ResidentBaseLoadRecord, ResidentStepLayout, RuntimeFailure,
};
use ort::{session::Session, value::{DynValue, Tensor}};
use super::OnnxResidentBase;
use crate::resident_base::{
    cache_state_name::cache_state_name, run_step_exclusive::run_step_exclusive, zeroed_states::zeroed_states,
};
use crate::ResidentBase;

type Values = Vec<(String, DynValue)>;
type StepResult = Result<Values, Box<dyn Error + Send + Sync>>;

impl ResidentBase for OnnxResidentBase {
    type StepInputs = Values;
    type StepOutputs = Values;

    fn base_manifest(&self) -> &LoraBaseManifest { &self.base_manifest }
    fn step_layout(&self) -> &ResidentStepLayout { &self.step_layout }
    fn charge_bytes(&self) -> i64 { self.charge_bytes }

    fn fresh_states(&self) -> StepResult {
        zeroed_states(&self.step_layout)?.into_iter().map(|(name, data)| {
            let tensor = Tensor::from_array((self.step_layout.shape(), data))
                .map_err(|_| RuntimeFailure::InferenceFailed)?;
            Ok((name, tensor.into_dyn()))
        }).collect()
    }
    fn load_record(&self) -> &ResidentBaseLoadRecord { &self.load_record }

    fn adapter_for(&self, request: &LoraAdapterBoundRequest) -> Result<Arc<LoraAdapter>, LoraRefusal> {
        self.cache.adapter_for(request)
    }

    fn prefill(&self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: Values) -> StepResult {
        self.run(Some(&self.prefill), request, adapter, inputs)
    }

    fn decode(&self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: Values) -> StepResult {
        self.run(Some(&self.decode), request, adapter, inputs)
    }

    fn extend(&self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: Values) -> StepResult {
        self.run(self.extend.as_ref(), request, adapter, inputs)
    }
}

impl OnnxResidentBase {
    fn run(&self, session: Option<&Mutex<Session>>, request: &LoraAdapterBoundRequest,
        choice: ResidentAdapterChoice, inputs: Values) -> StepResult {
        if now_millis() >= request.deadline_millis {
            return Err(RuntimeFailure::DeadlineExceeded.into());
        }
        let adapter = resolve_resident_adapter(choice, request, &self.base_manifest, &self.cache)?;
        let feed = Self::feed(&adapter, &self.base_manifest, inputs)?;
        run_step_exclusive(session, |session| {
            let outputs = session.run(feed).map_err(|_| RuntimeFailure::InferenceFailed)?;
            Ok(outputs.into_iter().map(|(name, value)| {
                (cache_state_name(name, self.step_layout.names()).to_owned(), value)
            }).collect())
        }).map_err(Into::into)
    }

    pub(super) fn feed(adapter: &LoraAdapter, base: &LoraBaseManifest, mut inputs: Values) -> StepResult {
        let names: Vec<_> = inputs.iter().map(|(name, _)| name.as_str()).collect();
        for tensor in lora_feed(adapter, base, &names)? {
            let values: Vec<_> = tensor.bits.iter().copied().map(f16::from_bits).collect();
            let value = Tensor::from_array((tensor.shape.clone(), values))
                .map_err(|_| RuntimeFailure::InferenceFailed)?;
            inputs.push((tensor.name.clone(), value.into_dyn()));
        }
        Ok(inputs)
    }
}
