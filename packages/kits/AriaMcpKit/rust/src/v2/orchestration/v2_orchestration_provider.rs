use uuid::Uuid;

use super::{
    V2ConfirmMigrationRequest, V2FederatedSearchData, V2FederatedSearchRequest, V2MigrationConfirmationData,
    V2MigrationData, V2OrchestrationFailure, V2RunMigrationRequest, V2SynthesisData, V2SynthesizeRequest,
};

/// Direct lower-kit interface.  Real selected-surface adapters bind these to
/// `run_grounded_synthesis`, migration live APIs, and `federated_recall`.
/// `now_millis` on every method is the dispatch instant in Unix epoch
/// milliseconds, supplied by the access surface; no implementor reads the
/// wall clock.
pub trait V2OrchestrationProvider: Send + Sync {
    /// Grounded synthesis at the dispatch instant `now_millis` (epoch ms).
    fn synthesize(&self, request: V2SynthesizeRequest, selected_estate_id: Uuid, now_millis: i64) -> Result<V2SynthesisData, V2OrchestrationFailure>;
    /// Migration candidate evaluation at the dispatch instant `now_millis` (epoch ms).
    fn run_migration(&self, request: V2RunMigrationRequest, selected_estate_id: Uuid, now_millis: i64) -> Result<V2MigrationData, V2OrchestrationFailure>;
    /// Migration confirmation at the dispatch instant `now_millis` (epoch ms).
    fn confirm_migration(&self, request: V2ConfirmMigrationRequest, selected_estate_id: Uuid, now_millis: i64) -> Result<V2MigrationConfirmationData, V2OrchestrationFailure>;
    /// Federated search at the dispatch instant `now_millis` (epoch ms).
    fn federated_search(&self, request: V2FederatedSearchRequest, selected_estate_id: Uuid, now_millis: i64) -> Result<V2FederatedSearchData, V2OrchestrationFailure>;
}
