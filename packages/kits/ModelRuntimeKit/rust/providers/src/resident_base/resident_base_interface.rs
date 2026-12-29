use std::error::Error;
use std::sync::Arc;
use model_runtime_kit::{LoraAdapter, LoraAdapterBoundRequest, LoraBaseManifest, LoraRefusal,
    ResidentAdapterChoice, ResidentBaseLoadRecord, ResidentStepLayout};

pub trait ResidentBase: Send + Sync {
    type StepInputs;
    type StepOutputs;

    fn base_manifest(&self) -> &LoraBaseManifest;
    fn step_layout(&self) -> &ResidentStepLayout;
    fn fresh_states(&self) -> Result<Self::StepInputs, Box<dyn Error + Send + Sync>>;
    fn charge_bytes(&self) -> i64;
    fn load_record(&self) -> &ResidentBaseLoadRecord;
    fn adapter_for(&self, request: &LoraAdapterBoundRequest) -> Result<Arc<LoraAdapter>, LoraRefusal>;
    fn prefill(&self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: Self::StepInputs)
        -> Result<Self::StepOutputs, Box<dyn Error + Send + Sync>>;
    fn decode(&self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: Self::StepInputs)
        -> Result<Self::StepOutputs, Box<dyn Error + Send + Sync>>;
    fn extend(&self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: Self::StepInputs)
        -> Result<Self::StepOutputs, Box<dyn Error + Send + Sync>>;
}
