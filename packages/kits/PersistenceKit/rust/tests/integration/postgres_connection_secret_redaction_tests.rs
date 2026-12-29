// codechi:test zit
use super::postgres_connection_secret_redaction_support::{check_server_error, schema, storage};
use persistence_kit::Storage;

#[test]
fn open_error_carries_no_connection_secret_tls() {
    check_server_error("postgres connect (TLS): ");
}

#[test]
fn open_error_carries_no_connection_secret_plaintext() {
    const CHILD_MARKER: &str = "PERSISTENCEKIT_PLAINTEXT_REDACTION_TEST_CHILD";
    if std::env::var_os(CHILD_MARKER).is_none() {
        if crate::common::pg_base_url("open_error_plaintext_parent").is_none() {
            return;
        }
        let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
            .args([
                "postgres_connection_secret_redaction_tests::open_error_carries_no_connection_secret_plaintext",
                "--exact",
                "--test-threads=1",
            ])
            .env(CHILD_MARKER, "1")
            .env("ARIA_MCP_POSTGRES_TLS", "disable")
            .output()
            .expect("run plaintext assertions in child process");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("running 1 test"),
            "plaintext child failed ({:?})\nstdout:\n{}\nstderr:\n{}",
            output.status, stdout, String::from_utf8_lossy(&output.stderr),
        );
        return;
    }
    check_server_error("postgres connect: ");
}

#[test]
fn open_error_without_server_message_keeps_its_cause() {
    let url = "postgresql://moot:p%40ss%3Aw%2Frd@127.0.0.1:1/p%40ss%3Aw%2Frd";
    let s = storage(url);
    let err = s.open(&schema()).expect_err("open on a refused port must fail");
    let _ = s.close();
    for text in [format!("{err}"), format!("{err:?}")] {
        assert!(!text.contains("p@ss:w/rd"), "error carries the decoded password");
        assert!(!text.contains("p%40ss%3Aw%2Frd"), "error carries the encoded password");
        assert!(!text.contains(url), "error carries the URL");
        assert!(text.contains("postgres connect"), "error omits the connection context: {text}");
        assert!(text.to_lowercase().contains("refused"), "error omits the cause: {text}");
    }
}

#[test]
fn open_error_with_secret_in_unresolvable_host_redacts_its_cause() {
    let url = "postgresql://moot:s3cretpw@s3cretpw.invalid:5432/estate";
    let s = storage(url);
    let err = s.open(&schema()).expect_err("open with an unresolvable host must fail");
    let _ = s.close();
    for text in [format!("{err}"), format!("{err:?}")] {
        assert!(!text.contains("s3cretpw"), "error carries the password");
        assert!(!text.contains(url), "error carries the URL");
        assert!(text.contains("postgres connect"), "error omits the connection context: {text}");
    }
}
