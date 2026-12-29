// codechi:test zit
use queuekit::FilesystemBackend;

use crate::support::{backend_with_broken, complete, complete_batch, in_flight, reclaim, release, Cur, Outcome};

#[test]
fn filesystem_cur_listing_is_empty_when_missing_and_unavailable_otherwise() {
    let rows: [(&str, &str, Cur, fn(&FilesystemBackend) -> Outcome, Outcome); 12] = [
        ("complete, cur missing", "cur", Cur::Missing, complete, Outcome::JobNotFound("job1".into())),
        ("release, cur missing", "cur", Cur::Missing, release, Outcome::JobNotFound("job1".into())),
        ("complete_batch, cur missing", "cur", Cur::Missing, complete_batch, Outcome::Completed(0)),
        ("in_flight, cur missing", "cur", Cur::Missing, in_flight, Outcome::InFlight(Vec::new())),
        ("reclaim_in_flight, cur missing", "cur", Cur::Missing, reclaim, Outcome::Completed(0)),
        ("complete, cur a regular file", "cur", Cur::RegularFile, complete, Outcome::BackendUnavailable),
        ("release, cur a regular file", "cur", Cur::RegularFile, release, Outcome::BackendUnavailable),
        ("complete_batch, cur a regular file", "cur", Cur::RegularFile, complete_batch, Outcome::BackendUnavailable),
        ("in_flight, cur a regular file", "cur", Cur::RegularFile, in_flight, Outcome::BackendUnavailable),
        ("reclaim_in_flight, cur a regular file", "cur", Cur::RegularFile, reclaim, Outcome::BackendUnavailable),
        ("reclaim_in_flight, claim missing", "claim", Cur::Missing, reclaim, Outcome::Completed(0)),
        ("reclaim_in_flight, claim a regular file", "claim", Cur::RegularFile, reclaim, Outcome::BackendUnavailable),
    ];
    let mut failures = Vec::new();
    for (name, directory, state, operation, expected) in rows {
        let root = std::env::temp_dir().join(format!("queuekit-listing-{}", uuid::Uuid::new_v4()));
        let got = operation(&backend_with_broken(&root, directory, state));
        std::fs::remove_dir_all(&root).unwrap();
        if got != expected {
            failures.push(format!("{name}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
