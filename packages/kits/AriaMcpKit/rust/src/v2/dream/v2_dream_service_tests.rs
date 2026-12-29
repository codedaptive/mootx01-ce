// codechi:test rit
use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;
use uuid::Uuid;

use super::test_doubles::{AdmittingAuthority, Authority, CountingLower, Lower, RefusingAuthority};
use super::test_support::{test_admission, FIXED_SESSION_ID};
use super::{V2DreamAdmission, V2DreamError, V2DreamRequest, V2DreamService, V2DreamSourceOutcome, V2DreamStatus};

#[test]
fn service_preserves_an_observed_scheduler_status() {
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> = Arc::new(
        locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(0, None).expect("store"),
    );
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator
        .open(store, locus_kit::estate_types::OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    let admission = V2DreamAdmission {
        estate_id: Uuid::nil(), estate_handle: handle, caller_binding: "caller".to_owned(),
        authorization_generation: "generation".to_owned(), now_millis: 0,
        session_id: FIXED_SESSION_ID.to_owned(),
    };
    let service = V2DreamService::new(Authority { admission }, Lower(V2DreamSourceOutcome::AlreadyRunning));
    let result = service.execute(V2DreamRequest { estate_id: None, now_millis: None, associates: None }).expect("status result");
    assert_eq!(result.status, V2DreamStatus::AlreadyRunning);
    assert_eq!(result.cycle, None);
}

/// An out-of-range argument short-circuits before the lower. The call count
/// is the load-bearing half: it proves the destructive dreaming cycle is
/// unreachable with a rejected clock, rather than merely that the caller
/// saw an error.
#[test]
fn service_invalid_argument_never_reaches_the_lower() {
    let calls = Arc::new(Mutex::new(0usize));
    let seen_now = Arc::new(Mutex::new(None));
    let service = V2DreamService::new(
        RefusingAuthority,
        CountingLower { calls: Arc::clone(&calls), seen_now: Arc::clone(&seen_now) },
    );

    let error = service
        .execute(V2DreamRequest {
            estate_id: None,
            now_millis: Some(1_900_000_000_000),
            associates: None,
        })
        .expect_err("an out-of-range now must not succeed");

    assert!(
        matches!(error, V2DreamError::InvalidArgument(_)),
        "the authority's InvalidArgument must stay an InvalidArgument, not become Unavailable: {error:?}"
    );
    assert_eq!(
        *calls.lock().unwrap(), 0,
        "the lower must not run when the clock is out of range"
    );
    assert_eq!(
        *seen_now.lock().unwrap(), None,
        "no instant may reach the lower on a refused admission"
    );
}

/// The instant the lower stamps is the one the caller proposed, not the
/// authority's own clock. Asserting the value rather than the absence of an
/// error is what catches the argument being decoded and then dropped.
#[test]
fn service_stamps_the_admitted_caller_instant() {
    let proposed = 1_600_000_000_000i64;
    let calls = Arc::new(Mutex::new(0usize));
    let seen_now = Arc::new(Mutex::new(None));
    let service = V2DreamService::new(
        AdmittingAuthority { admission: test_admission() },
        CountingLower { calls: Arc::clone(&calls), seen_now: Arc::clone(&seen_now) },
    );

    service
        .execute(V2DreamRequest {
            estate_id: None,
            now_millis: Some(proposed),
            associates: None,
        })
        .expect("an in-range now must complete");

    assert_eq!(*calls.lock().unwrap(), 1, "the lower must run for an admitted instant");
    assert_eq!(
        *seen_now.lock().unwrap(), Some(proposed),
        "the lower must stamp the caller's instant, not the authority's clock"
    );
}

/// With no `now`, the authority's own instant is what reaches the lower.
/// This is the no-regression half: admitting the argument must not change
/// behaviour for callers that never send one.
#[test]
fn service_falls_back_to_the_authority_instant_when_now_is_absent() {
    let admission = test_admission();
    let authority_now = admission.now_millis;
    let calls = Arc::new(Mutex::new(0usize));
    let seen_now = Arc::new(Mutex::new(None));
    let service = V2DreamService::new(
        AdmittingAuthority { admission },
        CountingLower { calls: Arc::clone(&calls), seen_now: Arc::clone(&seen_now) },
    );

    service
        .execute(V2DreamRequest { estate_id: None, now_millis: None, associates: None })
        .expect("an absent now must complete");

    assert_eq!(*calls.lock().unwrap(), 1, "the lower must run when now is absent");
    assert_eq!(
        *seen_now.lock().unwrap(), Some(authority_now),
        "an absent now must leave the authority's instant in place"
    );
}
