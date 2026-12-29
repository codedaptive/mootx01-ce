// codechi:test zut
//! S-74: a failed or mismatched DQS configuration closes the connection and stays an
//! inner `Err`, after any initialization refusal.

use crate::*;
use super::support::*;
use crate::test_support::Scratch;
use rusqlite::ffi::{SQLITE_NOMEM, SQLITE_OK};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// SQLite owns this allocation after function registration and destroys it on close.
unsafe extern "C" fn dqs_close_observer_destroy(data: *mut std::ffi::c_void) {
    let closed = unsafe { Box::from_raw(data.cast::<Arc<AtomicUsize>>()) };
    closed.fetch_add(1, Ordering::SeqCst);
}

unsafe extern "C" fn dqs_close_observer_value(
    context: *mut rusqlite::ffi::sqlite3_context,
    _argc: i32,
    _argv: *mut *mut rusqlite::ffi::sqlite3_value,
) {
    unsafe { rusqlite::ffi::sqlite3_result_null(context) };
}

/// Registers once per connection; only its actual close destroys this function.
fn register_dqs_close_observer(connection: &Connection, closed: &Arc<AtomicUsize>) {
    let data = Box::into_raw(Box::new(Arc::clone(closed))).cast();
    let rc = unsafe {
        rusqlite::ffi::sqlite3_create_function_v2(
            connection.handle(),
            b"dqs_close_observer\0".as_ptr().cast(),
            0,
            rusqlite::ffi::SQLITE_UTF8,
            data,
            Some(dqs_close_observer_value),
            None,
            None,
            Some(dqs_close_observer_destroy),
        )
    };
    assert_eq!(rc, SQLITE_OK, "register the close observer");
}

/// D5: SQLite's unsupported operation must remain an inner engine error on either leg.
#[test]
fn dqs_configuration_failures_close_connection_and_stay_inner() {
    check_dqs_configuration_refusal(false);
}

/// D6: SQLITE_OK with an enabled effective value must fail closed on either leg.
#[test]
fn dqs_effective_value_mismatches_close_connection_and_stay_inner() {
    check_dqs_configuration_refusal(true);
}

/// Both failure legs destroy the connection; the observer never reads a freed handle.
fn check_dqs_configuration_refusal(effective_mismatch: bool) {
    use rusqlite::config::DbConfig::{SQLITE_DBCONFIG_DQS_DDL, SQLITE_DBCONFIG_DQS_DML};

    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            SQLITE_DQS_CONFIG_OVERRIDE.with(|cell| *cell.borrow_mut() = None);
        }
    }

    let dir = Scratch::new("dqs-config-refusal");
    for failed_config in [SQLITE_DBCONFIG_DQS_DML, SQLITE_DBCONFIG_DQS_DDL] {
        for path in [
            PathBuf::from(":memory:"),
            dir.0.join("first.sqlite"),
            dir.0.join("second.sqlite"),
        ] {
            let closed = Arc::new(AtomicUsize::new(0));
            let observed = Arc::clone(&closed);
            let calls = Arc::new(Mutex::new(Vec::new()));
            let observed_calls = Arc::clone(&calls);
            SQLITE_DQS_CONFIG_OVERRIDE.with(|cell| {
                *cell.borrow_mut() = Some(Box::new(move |connection, config| {
                    observed_calls.lock().unwrap().push(config as i32);
                    if config as i32 != failed_config as i32 {
                        return connection.set_db_config(config, false);
                    }
                    if matches!(config, SQLITE_DBCONFIG_DQS_DDL) {
                        assert!(!connection.db_config(SQLITE_DBCONFIG_DQS_DML)?);
                    }
                    register_dqs_close_observer(connection, &observed);
                    if effective_mismatch {
                        assert!(!connection.set_db_config(config, false)?);
                        // Real disable succeeds; only the reported effective value is corrupted.
                        return Ok(true);
                    }
                    let mut effective = -1;
                    // -1 is deliberately unsupported by SQLite, not a synthetic error code.
                    let rc = unsafe {
                        rusqlite::ffi::sqlite3_db_config(connection.handle(), -1, 0, &mut effective)
                    };
                    assert_eq!(rc, rusqlite::ffi::SQLITE_ERROR);
                    let message = unsafe {
                        std::ffi::CStr::from_ptr(rusqlite::ffi::sqlite3_errmsg(connection.handle()))
                    }
                    .to_string_lossy()
                    .into_owned();
                    Err(rusqlite::Error::SqliteFailure(
                        rusqlite::ffi::Error::new(rc),
                        Some(message),
                    ))
                }));
            });
            let restore = Restore;
            let result = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
                .expect("configuration failure is not process initialization refusal");
            match result {
                Err(rusqlite::Error::SqliteFailure(error, message)) => {
                    assert_eq!(i32::from(error.extended_code), rusqlite::ffi::SQLITE_ERROR);
                    assert!(
                        message.is_some(),
                        "retain the configuration error diagnostic"
                    );
                }
                other => panic!("expected the injected engine error, got {other:?}"),
            }
            assert_eq!(
                closed.load(Ordering::SeqCst),
                1,
                "connection closed exactly once"
            );
            let expected = if matches!(failed_config, SQLITE_DBCONFIG_DQS_DML) {
                vec![SQLITE_DBCONFIG_DQS_DML as i32]
            } else {
                vec![
                    SQLITE_DBCONFIG_DQS_DML as i32,
                    SQLITE_DBCONFIG_DQS_DDL as i32,
                ]
            };
            assert_eq!(*calls.lock().unwrap(), expected);
            drop(restore);
            // Fault injection cannot poison a subsequent independent public open.
            drop(open_connection("after config failure", ":memory:"));
        }
    }
}

/// D7: initialization refusal precedes opening, configuration, and connection cleanup.
#[test]
fn dqs_initialization_refusal_precedes_configuration_and_close() {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            SQLITE_DQS_CONFIG_OVERRIDE.with(|cell| *cell.borrow_mut() = None);
        }
    }

    let dir = Scratch::new("dqs-init-refusal");
    let calls = Arc::new(AtomicUsize::new(0));
    let closed = Arc::new(AtomicUsize::new(0));
    let observed_calls = Arc::clone(&calls);
    let observed_closed = Arc::clone(&closed);
    SQLITE_DQS_CONFIG_OVERRIDE.with(|cell| {
        *cell.borrow_mut() = Some(Box::new(move |connection, _config| {
            observed_calls.fetch_add(1, Ordering::SeqCst);
            // If configuration is wrongly reached, observe the resulting actual close too.
            register_dqs_close_observer(connection, &observed_closed);
            Err(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
                Some("configuration must not follow initialization refusal".into()),
            ))
        }));
    });
    let _restore = Restore;
    let seam = Arc::new(SqliteInitializeOverride::new(|| SQLITE_NOMEM));
    with_sqlite_initialize_override(Arc::clone(&seam), || {
        for path in [
            PathBuf::from(":memory:"),
            dir.0.join("first.sqlite"),
            dir.0.join("second.sqlite"),
        ] {
            let result = sqlite_open_v2(&path, rusqlite::OpenFlags::default());
            assert_eq!(result.err(), Some(refusal(SQLITE_NOMEM)));
            if path != Path::new(":memory:") {
                assert!(
                    !path.exists(),
                    "initialization refusal created {}",
                    path.display()
                );
            }
        }
    });
    assert_eq!(seam.initialiser_runs(), 1);
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no configuration callback");
    assert_eq!(closed.load(Ordering::SeqCst), 0, "no close callback");
}
