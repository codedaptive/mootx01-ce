use super::*;
use fact_extraction_kit_providers::test_support::StandaloneSelectorStandIn;
use std::cell::Cell;

#[derive(Default)]
pub(super) struct CountingRuntime {
    pub(super) register: Cell<usize>,
    pub(super) reserve: Cell<usize>,
    pub(super) session: Cell<usize>,
    pub(super) classify: Cell<usize>,
    pub(super) classify_failure: Option<RuntimeFailure>,
    pub(super) release: Cell<usize>,
}
impl SelectorRuntime for CountingRuntime {
    fn register(&self, _: ModelPackageDescriptor) -> Result<(), RuntimeFailure> {
        self.register.set(self.register.get() + 1);
        Ok(())
    }
    fn reserve(&self, request: RuntimeReserveRequest) -> Result<RuntimeReservation, RuntimeFailure> {
        self.reserve.set(self.reserve.get() + 1);
        Ok(RuntimeReservation {
            lease_id: uuid::Uuid::new_v4(), owner_id: request.owner_id,
            package_id: request.package_id, priority: request.priority,
            reserved_bytes: request.request_bytes, deadline_millis: request.deadline_millis,
        })
    }
    fn session(&self, package_id: &str, _: &RuntimeReservation) -> Result<RuntimeSession, RuntimeFailure> {
        self.session.set(self.session.get() + 1);
        Ok(RuntimeSession { session_id: uuid::Uuid::new_v4(), package_id: package_id.into(), host: RuntimeHostPolicy::Inline })
    }
    fn classify(&self, _: &RuntimeSession, request: &ClassificationRequest) -> Result<RuntimeClassification, RuntimeFailure> {
        self.classify.set(self.classify.get() + 1);
        if let Some(failure) = &self.classify_failure {
            return Err(failure.clone());
        }
        Ok(RuntimeClassification {
            request_id: request.request_id,
            scores: request.labels.iter().map(|label| RuntimeScore { label_id: label.id.clone(), value: 0.9 }).collect(),
            covered_labels: request.labels.len(), truncated: false,
        })
    }
    fn release(&self, _: &RuntimeReservation) {
        self.release.set(self.release.get() + 1);
    }
}

pub(super) fn stand_in_selector(fixture: &ArcticLoadFixture) -> ManagedSelector {
    ManagedSelector {
        policy: Box::new(StandaloneSelectorStandIn::new(&fixture.directory.join("vocab.txt"), None, None).unwrap()),
        descriptor: fixture.standalone_descriptor(), owner_id: "test-owner".into(),
        labels: vec![RuntimeLabel { id: serde_json::to_string(&("categories", "age")).unwrap(), text: "age".into() }],
    }
}
