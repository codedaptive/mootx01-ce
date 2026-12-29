use super::{support::open_one, *};

#[test]
fn a_retrain_stopped_by_a_close_commits_nothing() {
    let (coord, handle) = open_one();
    let span = coord.open_derived_rebuild_span(&handle);
    let generation = coord.recall_generation(&handle);
    let ran = RetrainRan { span, outcome: Ok(true), provider_train: Err(ProviderTrainingStop::NotOpen), progress: None };
    assert_eq!(coord.commit_retrain(&handle, ran),
        Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid }));
    assert!(coord.derived_rebuild_active(&handle));
    assert_eq!(coord.recall_generation(&handle), generation);
    assert!(!coord.last_reindex_completed.borrow().contains_key(&handle));
}
