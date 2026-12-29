// provider_training_job.rs: `ProviderTrainingJob`, one provider's training job; it re-exports `PreparedProviderTraining` from `provider_training_job/prepared_provider_training.rs`.

mod prepared_provider_training;
pub(in crate::content_engine) use prepared_provider_training::PreparedProviderTraining;

pub(super) struct ProviderTrainingJob {
    pub(super) slot_index: usize,
    pub(super) model_id: String,
    pub(super) model_version: String,
    pub(super) fresh_basis_blob: Vec<u8>,
}
