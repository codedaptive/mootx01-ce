// codechi:test zit
//! The PostgreSQL connection pool's construction, capacity, exhaustion timeout and close, without a server.

use super::*;
use crate::{BackendConfiguration, EstateConfiguration};

/// Build a pool config that will fail on every real connect attempt.
/// Used to exercise pool construction and timeout without a live server.
fn unreachable_config(pool_size: usize, timeout_secs: f64) -> EstateConfiguration {
    EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: "postgres://nobody@127.0.0.1:1/nonexistent".into(),
            pool_size,
            connection_timeout_secs: timeout_secs,
            idle_timeout_secs: 30.0,
        },
    )
}

/// Pool::new does not connect eagerly — construction succeeds even when
/// the server is unreachable. Connections are created only on checkout.
#[test]
fn pool_construction_is_lazy() {
    // PostgresStorage::new must succeed without touching the network.
    let cfg = unreachable_config(2, 0.1);
    let result = PostgresStorage::new(cfg);
    assert!(
        result.is_ok(),
        "PostgresStorage::new should not connect eagerly; got: {:?}",
        result.err()
    );
}

/// With no live server, checkout on a pool of size >= 1 returns
/// BackendError (connect failed). The pool must not deadlock or hang
/// beyond the timeout window.
#[test]
fn pool_checkout_fails_fast_without_server() {
    let cfg = unreachable_config(1, 0.05); // 50ms timeout
    let storage = PostgresStorage::new(cfg).unwrap();
    let result = storage.checkout();
    assert!(
        result.is_err(),
        "checkout with unreachable server must fail"
    );
}

/// A closed pool refuses new checkouts with BackendUnavailable.
/// close() is idempotent (second call must not panic).
#[test]
fn pool_close_refuses_checkouts() {
    let cfg = unreachable_config(2, 0.1);
    let storage = PostgresStorage::new(cfg).unwrap();
    storage.close().unwrap();
    let result = storage.checkout();
    assert!(
        matches!(result, Err(StorageError::BackendUnavailable { .. })),
        "closed pool must return BackendUnavailable; got {:?}",
        result
    );
    // Second close must not panic.
    storage.close().unwrap();
}

/// PoolExhausted timeout fires within a reasonable window when the pool
/// is genuinely full. Simulated by pool_size = 0 (cap of zero means
/// every checkout immediately enters the wait loop and times out).
#[test]
fn pool_exhaustion_returns_pool_exhausted_error() {
    // pool_size = 0: cap is zero, so checkout always waits and times out.
    let pool = Pool::new(
        "postgres://nobody@127.0.0.1:1/nonexistent".into(),
        ESTATE_SCHEMA_NAME.into(),
        0,    // pool_size = 0 -> pool is always full
        0.05, // 50ms timeout
        30.0,
    );
    let t_start = std::time::Instant::now();
    let result = pool.checkout();
    let elapsed = t_start.elapsed();
    assert!(
        matches!(result, Err(StorageError::PoolExhausted { timeout_secs }) if (timeout_secs - 0.05).abs() < 1e-9),
        "must return PoolExhausted; got {:?}",
        result
    );
    // Keep the timeout's lower bound; ten seconds is a hang watchdog.
    assert!(
        elapsed >= Duration::from_millis(40),
        "timeout fired too early: {:?}",
        elapsed
    );
    assert!(
        elapsed < Duration::from_secs(10),
        "pool exhaustion did not return before the hang watchdog: {:?}",
        elapsed
    );
}

/// close() wakes blocked checkouts with BackendUnavailable.
#[test]
fn pool_close_wakes_blocked_checkouts() {
    use std::thread;

    let pool = Arc::new(Pool::new(
        "postgres://nobody@127.0.0.1:1/nonexistent".into(),
        ESTATE_SCHEMA_NAME.into(),
        0,   // pool_size = 0 -> always blocks
        5.0, // 5s timeout -- long enough that the thread would block
        30.0,
    ));

    let pool2 = pool.clone();
    let handle = thread::spawn(move || pool2.checkout());

    // Give the thread time to enter the wait loop.
    std::thread::sleep(Duration::from_millis(30));

    // Close the pool -- must wake the blocked checkout.
    pool.close();

    let result = handle.join().expect("thread panicked");
    assert!(
        matches!(result, Err(StorageError::BackendUnavailable { .. })),
        "close() must wake blocked checkouts with BackendUnavailable; got {:?}",
        result
    );
}

/// idle_timeout_secs is accepted in EstateConfiguration without error
/// (the field is stored in the BackendConfiguration variant). Verifies
/// the config surface: the field is accepted and ignored.
#[test]
fn idle_timeout_accepted_in_config() {
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: "postgres://nobody@127.0.0.1:1/nonexistent".into(),
            pool_size: 4,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 120.0,
        },
    );
    // Construction must succeed; idle_timeout is stored, not acted on.
    let result = PostgresStorage::new(cfg);
    assert!(result.is_ok());
}

#[test]
fn parse_reason_names_no_input_character() {
    let cases = [
        (
            "host=db password Q9Z7XW",
            "invalid connection string: unexpected character",
        ),
        (
            "host=db password=ab Q9Z7XW=x",
            "invalid connection string: unknown option",
        ),
        (
            "host=db port=notaport",
            "invalid connection string: invalid value for option `port`",
        ),
    ];

    for (index, (input, expected)) in cases.iter().enumerate() {
        let row = index + 1;
        let err = match parse_connection_string(input) {
            Ok(_) => panic!("row {row}: expected an error"),
            Err(err) => err,
        };
        match &err {
            StorageError::InvalidConfiguration { reason } => {
                assert!(reason.as_str() == *expected, "row {row}: incorrect reason");
            }
            _ => panic!("row {row}: incorrect error variant"),
        }
        if row <= 2 {
            let display = format!("{err}");
            let debug = format!("{err:?}");
            for ch in "Q9Z7XW".chars() {
                assert!(!display.contains(ch), "row {row}: display contains secret character");
                assert!(!debug.contains(ch), "row {row}: debug contains secret character");
            }
        }
    }
}
