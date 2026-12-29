//! The estate check and provider calls of `V2OrchestrationService`.
use uuid::Uuid;

use super::{
    V2ConfirmMigrationRequest, V2FederatedSearchData, V2FederatedSearchRequest, V2MigrationConfirmationData,
    V2MigrationData, V2OrchestrationFailure, V2OrchestrationProvider, V2OrchestrationService, V2RunMigrationRequest,
    V2SynthesisData, V2SynthesizeRequest,
};

impl<P: V2OrchestrationProvider> V2OrchestrationService<P> {
    pub fn new(selected_estate_id: Uuid, provider: P) -> Self { Self { selected_estate_id, provider } }

    pub fn provider(&self) -> &P { &self.provider }

    pub fn synthesize(&self, request: V2SynthesizeRequest, now_millis: i64) -> Result<V2SynthesisData, V2OrchestrationFailure> {
        self.validate(request.estate_id)?;
        self.provider.synthesize(request, self.selected_estate_id, now_millis)
    }

    /// Candidate evaluation has no promotion side effect. Confirmation remains
    /// an explicit later call to `confirm_migration`.
    pub fn run_migration(&self, request: V2RunMigrationRequest, now_millis: i64) -> Result<V2MigrationData, V2OrchestrationFailure> {
        self.validate(request.estate_id)?;
        self.provider.run_migration(request, self.selected_estate_id, now_millis)
    }

    pub fn confirm_migration(&self, request: V2ConfirmMigrationRequest, now_millis: i64) -> Result<V2MigrationConfirmationData, V2OrchestrationFailure> {
        self.validate(request.estate_id)?;
        self.provider.confirm_migration(request, self.selected_estate_id, now_millis)?.verify()
    }

    pub fn federated_search(&self, request: V2FederatedSearchRequest, now_millis: i64) -> Result<V2FederatedSearchData, V2OrchestrationFailure> {
        if request.requester_estate_id.is_some_and(|id| id != self.selected_estate_id) { return Err(V2OrchestrationFailure::EstateUnavailable); }
        self.provider.federated_search(request, self.selected_estate_id, now_millis)
    }

    fn validate(&self, requested: Option<Uuid>) -> Result<(), V2OrchestrationFailure> {
        if requested.is_some_and(|id| id != self.selected_estate_id) { Err(V2OrchestrationFailure::EstateUnavailable) } else { Ok(()) }
    }
}
