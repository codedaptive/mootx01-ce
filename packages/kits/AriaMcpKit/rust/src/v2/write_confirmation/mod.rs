//! The reply projections of the v2 write operations.
//!
//! Each builder takes the call's argument object (an absent key means the
//! caller omitted it) and the lower layer's outcome as wire data, and returns
//! the `structuredContent.data` object and `content[0].text` of the success
//! reply; the handler adds the envelope and meta. A reply carries only what the
//! server minted, chose or counted. The builders are pure, and each returns
//! what its Swift twin (`AriaV2*Confirmation`, `AriaV2MaintenanceReply`)
//! returns for the same inputs.

mod contradiction_confirmation;
mod contradiction_confirmation_impl;
mod data_mobility_confirmation;
mod data_mobility_confirmation_impl;
mod data_mobility_reclassify_confirmation;
mod data_mobility_vault_confirmation;
mod dream_confirmation;
mod dream_confirmation_impl;
mod fact_filing_confirmation;
mod fact_filing_confirmation_impl;
mod file_memory_confirmation;
mod file_memory_confirmation_impl;
mod journal_write_confirmation;
mod journal_write_confirmation_impl;
mod json_fields;
mod maintenance_reply;
mod maintenance_reply_impl;
mod memory_mutation_confirmation;
mod memory_mutation_confirmation_impl;
mod migration_confirmation;
mod migration_confirmation_impl;
mod setting_set_confirmation;
mod setting_set_confirmation_impl;
mod v2_write_confirmation;
mod v2_write_confirmation_impl;

pub use contradiction_confirmation::V2ContradictionConfirmation;
pub use data_mobility_confirmation::V2DataMobilityConfirmation;
pub use dream_confirmation::V2DreamConfirmation;
pub use fact_filing_confirmation::V2FactFilingConfirmation;
pub use file_memory_confirmation::V2FileMemoryConfirmation;
pub use journal_write_confirmation::V2JournalWriteConfirmation;
pub use maintenance_reply::V2MaintenanceReply;
pub use memory_mutation_confirmation::V2MemoryMutationConfirmation;
pub use migration_confirmation::V2MigrationConfirmation;
pub use setting_set_confirmation::V2SettingSetConfirmation;
pub use v2_write_confirmation::V2WriteConfirmation;
