// codechi:test rit
// Swift's queue-timeout and cancellation cases do not apply at this Rust layer.
// A queue-level timeout never reaches this helper: CorpusKit's `drain_await_error`
// maps it to `CorpusKitError::DrainTimeout` first, so the helper sees only
// `CorpusKitError`. The Rust wait runs on a plain thread with no cancellation
// point, so there is no cancelled outcome to test.
use std::cell::Cell;
use std::time::Duration;

use corpus_kit::CorpusKitError;

use crate::await_drain_retrying_timeout::await_drain_retrying_timeout;

#[test]
fn retry_rule() {
    use CorpusKitError::{DrainTimeout, StoreUnavailable};

    let timeout = || DrainTimeout { pending: 1, in_flight: 0 };
    let other = || StoreUnavailable("store unavailable".into());
    let rows = [
        (
            "timeout, timeout, drained",
            None,
            vec![Err(timeout()), Err(timeout()), Ok(())],
            Ok(()),
            3,
            vec![timeout(), timeout()],
        ),
        (
            "other error first",
            None,
            vec![Err(other()), Ok(())],
            Err(other()),
            1,
            vec![],
        ),
        (
            "timeout then other error",
            None,
            vec![Err(timeout()), Err(other()), Ok(())],
            Err(other()),
            2,
            vec![timeout()],
        ),
        (
            "budget spent",
            Some(Duration::from_secs(60)),
            vec![
                Err(DrainTimeout { pending: 7, in_flight: 1 }),
                Err(DrainTimeout { pending: 5, in_flight: 2 }),
                Err(DrainTimeout { pending: 3, in_flight: 3 }),
                Ok(()),
            ],
            Err(DrainTimeout { pending: 5, in_flight: 2 }),
            2,
            vec![DrainTimeout { pending: 7, in_flight: 1 }],
        ),
    ];

    for (name, budget, steps, expected, expected_attempts, expected_timeouts) in rows {
        let attempts = Cell::new(0u32);
        let mut steps = steps.into_iter();
        let mut windows = Vec::new();
        let mut timeouts = Vec::new();
        let result = await_drain_retrying_timeout(
            Duration::from_secs(30),
            budget,
            || Duration::from_secs(30) * attempts.get(),
            |window| {
                windows.push(window);
                attempts.set(attempts.get() + 1);
                steps.next().unwrap_or_else(|| panic!("{name}: unexpected attempt"))
            },
            |error| timeouts.push(error.clone()),
        );
        assert_eq!(result, expected, "{name}: result");
        assert_eq!(attempts.get(), expected_attempts, "{name}: attempts");
        assert!(windows.iter().all(|window| *window == Duration::from_secs(30)), "{name}: windows {windows:?}");
        assert_eq!(timeouts, expected_timeouts, "{name}: retried timeouts");
    }
}
