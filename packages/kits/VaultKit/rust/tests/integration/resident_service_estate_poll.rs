use std::thread;
use std::time::{Duration, Instant};

use vault_kit::test_seams::{MemoryVault, ResidentServiceSeams};
use vault_kit::VaultResidentService;

use super::resident_service_lifecycle::service;

/// Far longer than a woken thread needs to return, far shorter than the
/// fixture's one-hour estate-poll interval.
const RETURN_DEADLINE: Duration = Duration::from_secs(15);

/// The estate-poll thread count once it reaches `expected`, or as it stands
/// at the deadline.
fn estate_poll_threads_reaching(service: &VaultResidentService, expected: usize) -> usize {
    let deadline = Instant::now() + RETURN_DEADLINE;
    loop {
        let count = service.estate_poll_thread_count();
        if count == expected || Instant::now() >= deadline {
            return count;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn stop_wakes_the_estate_poll_thread_before_its_interval_ends() {
    let service = service(&MemoryVault::new());
    assert_eq!(service.estate_poll_thread_count(), 0);
    service.start().unwrap();
    assert_eq!(service.estate_poll_thread_count(), 1);
    service.stop();
    assert_eq!(estate_poll_threads_reaching(&service, 0), 0);
}

#[test]
fn a_restart_leaves_one_estate_poll_thread() {
    let service = service(&MemoryVault::new());
    service.start().unwrap();
    service.stop();
    service.start().unwrap();
    assert_eq!(estate_poll_threads_reaching(&service, 1), 1);
    service.stop();
    assert_eq!(estate_poll_threads_reaching(&service, 0), 0);
}
