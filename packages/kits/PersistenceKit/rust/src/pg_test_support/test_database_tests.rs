// codechi:test zit
use super::{database_name, with_database};

#[test]
fn database_name_matches_literal_vectors() {
    assert_eq!(
        database_name(4242, uuid::Uuid::from_u128(0x0123456789abcdef0123456789abcdef)),
        "moot_test_4242_0123456789abcdef0123456789abcdef"
    );
    assert_eq!(
        database_name(1, uuid::Uuid::from_u128(0x000000000000000000000000000001ab)),
        "moot_test_1_000000000000000000000000000001ab"
    );
}

#[test]
fn database_name_has_sweepable_shape_and_pid_round_trip() {
    let mut random = 0x0123456789abcdef0123456789abcdef_u128;
    for pid in [0, 1, 4242, u32::MAX] {
        for _ in 0..128 {
            random = random
                .wrapping_mul(0x2360ed051fc65da44385df649fccf645)
                .wrapping_add(0x5851f42d4c957f2d14057b7ef767814f);
            let name = database_name(pid, uuid::Uuid::from_u128(random));
            assert!(name.starts_with("moot_test_"));
            let mut parts = name.split('_');
            assert_eq!(parts.next(), Some("moot"));
            assert_eq!(parts.next(), Some("test"));
            assert_eq!(parts.next().unwrap().parse::<u32>().unwrap(), pid);
            let suffix = parts.next().unwrap();
            assert_eq!(suffix.len(), 32);
            assert!(suffix.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));
            assert_eq!(parts.next(), None);
            assert_eq!(name.split('_').nth(2).unwrap().parse::<u32>().unwrap(), pid);
        }
    }
}

/// The per-test-database helper replaces only the database name: userinfo,
/// host, port and the query string survive, so it serves a trust-auth scratch
/// cluster and a password-auth one alike. No server needed.
#[test]
fn test_database_url_rewrite_keeps_everything_but_the_database() {
    assert_eq!(
        with_database("postgres://postgres@localhost:55442/postgres?sslmode=disable", "x"),
        "postgres://postgres@localhost:55442/x?sslmode=disable"
    );
    assert_eq!(
        with_database("postgresql://moot_test:pw@127.0.0.1:55432/moot_test", "x"),
        "postgresql://moot_test:pw@127.0.0.1:55432/x"
    );
    assert_eq!(with_database("postgres://u@h:1?sslmode=require", "x"), "postgres://u@h:1/x?sslmode=require");
    assert_eq!(with_database("postgres://u@h", "x"), "postgres://u@h/x");
    assert_eq!(with_database("host=h user=u dbname=d", "x"), "host=h user=u dbname=x");
    assert_eq!(with_database("host=h user=u", "x"), "host=h user=u dbname=x");
}

#[test]
fn with_database_preserves_password_and_query() {
    assert_eq!(
        with_database("postgres://u:p%40ss@h:5432/old?sslmode=disable&application_name=a", "x"),
        "postgres://u:p%40ss@h:5432/x?sslmode=disable&application_name=a"
    );
}

#[test]
fn with_database_replaces_middle_key_value_database() {
    assert_eq!(with_database("host=h dbname=d user=u", "x"), "host=h dbname=x user=u");
}

mod admin_reuse_tests {
    use super::super::{connect, database_dropper, run_drop_job, TestDatabase};
    use crate::pg_test_support::pg_base_url;
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::time::Duration;

    fn probe_key(base: &str) -> (String, String) {
        // Keep the first-use sweep off the probe's isolated connections.
        database_dropper(base);
        let application_name = format!("pk_admin_probe_{}", uuid::Uuid::new_v4().simple());
        let separator = if base.contains("://") {
            if base.contains('?') { "&" } else { "?" }
        } else {
            " "
        };
        (format!("{base}{separator}application_name={application_name}"), application_name)
    }

    fn terminate_probe_backends(base: &str, application_name: &str) {
        let mut admin = connect(base);
        let terminated = admin.query(
            "SELECT pg_terminate_backend(pid, 5000) FROM pg_stat_activity WHERE application_name = $1",
            &[&application_name],
        ).expect("terminate only this probe's backends");
        assert!(!terminated.is_empty(), "probe must have a backend to terminate");
        assert!(terminated.iter().all(|row| row.get::<_, bool>(0)));
        assert_eq!(admin.query_one(
            "SELECT count(*) FROM pg_stat_activity WHERE application_name = $1",
            &[&application_name],
        ).expect("count remaining probe backends").get::<_, i64>(0), 0);
    }

    fn database_exists(base: &str, name: &str) -> bool {
        connect(base).query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_database WHERE datname = $1)",
            &[&name],
        ).expect("look up the probe's database").get(0)
    }

    /// A terminated pooled admin client is replaced by one successful fresh CREATE retry.
    #[test]
    fn stale_pooled_admin_connection_is_replaced_by_one_fresh_retry() {
        let Some(base) = pg_base_url("stale_pooled_admin_connection_is_replaced_by_one_fresh_retry") else {
            return;
        };
        let (key, application_name) = probe_key(&base);
        let (db1, retried) = TestDatabase::create_reporting_retry(&key);
        assert!(!retried);
        terminate_probe_backends(&base, &application_name);
        let (db2, retried) = TestDatabase::create_reporting_retry(&key);
        assert!(retried);
        assert!(database_exists(&base, db2.name()));
        drop(db2);
        drop(db1);
    }

    /// A duplicate CREATE also fails on the fresh retry and retains the CREATE DATABASE panic.
    #[test]
    fn create_on_a_fresh_connection_fails_loudly() {
        let Some(base) = pg_base_url("create_on_a_fresh_connection_fails_loudly") else {
            return;
        };
        let (key, _) = probe_key(&base);
        let (db, retried) = TestDatabase::create_reporting_retry(&key);
        assert!(!retried);
        // The panic is caught here rather than by should_panic, so a run without a server still skips.
        let duplicate = std::panic::catch_unwind(|| {
            TestDatabase::create_named_reporting_retry(&key, db.name().to_string())
        });
        let payload = duplicate.err().expect("a duplicate CREATE must panic on its fresh retry");
        let message = payload.downcast_ref::<String>().map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or_default();
        assert!(message.starts_with(&format!("CREATE DATABASE {}", db.name())), "unexpected panic: {message}");
    }

    /// A dead cached DROP client is discarded, releases its waiter, and reconnects on the next job.
    #[test]
    fn failed_drop_discards_the_cached_client_and_releases_its_waiter() {
        let Some(base) = pg_base_url("failed_drop_discards_the_cached_client_and_releases_its_waiter") else {
            return;
        };
        let (key, application_name) = probe_key(&base);
        let (db, retried) = TestDatabase::create_reporting_retry(&key);
        assert!(!retried);
        let name = db.name().to_string();
        std::mem::forget(db);

        let mut cached = None;
        run_drop_job(&mut cached, key.clone(), format!("{name}_absent"), None);
        assert!(cached.as_ref().is_some_and(|(url, _)| url == &key));
        terminate_probe_backends(&base, &application_name);

        let (tx, rx) = mpsc::channel();
        run_drop_job(&mut cached, key.clone(), name.clone(), Some(tx));
        assert_eq!(rx.recv_timeout(Duration::from_secs(60)), Err(RecvTimeoutError::Disconnected));
        assert!(cached.is_none());
        assert!(database_exists(&base, &name));

        let (tx, rx) = mpsc::channel();
        run_drop_job(&mut cached, key.clone(), name.clone(), Some(tx));
        assert_eq!(rx.recv_timeout(Duration::from_secs(60)), Err(RecvTimeoutError::Disconnected));
        assert!(cached.as_ref().is_some_and(|(url, _)| url == &key));
        assert!(!database_exists(&base, &name));
    }
}

mod pid_liveness_tests {
    use super::super::pid_confirmed_dead;

    #[test]
    fn current_process_is_not_confirmed_dead() {
        let pid = i32::try_from(std::process::id()).expect("current pid fits in i32");
        assert!(!pid_confirmed_dead(pid));
    }

    #[test]
    fn pid_one_is_not_confirmed_dead() {
        assert!(!pid_confirmed_dead(1));
    }

    #[test]
    #[cfg(unix)]
    fn reaped_child_is_confirmed_dead() {
        let mut child = std::process::Command::new("true").spawn().expect("spawn child");
        let pid = i32::try_from(child.id()).expect("child pid fits in i32");
        assert!(child.wait().expect("reap child").success());
        assert!(pid_confirmed_dead(pid));
    }

    #[test]
    fn non_positive_pids_are_not_confirmed_dead() {
        assert!(!pid_confirmed_dead(0));
        assert!(!pid_confirmed_dead(-1));
    }
}
