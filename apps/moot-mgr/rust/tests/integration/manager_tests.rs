// manager_tests.rs (integration group) — manager tests that open a real stats store, reach a
// loopback socket or read real files: the manager core on a started store (the monitoring
// switch, retention, the status surface, the read-API payload builders), the CLI dispatch
// against a started manager, the daemon proxies against a stub daemon or a closed port, and
// ManagerConfig resolution from a scratch config directory. All in a temp dir; the real
// estate and ~/.mempalace are never touched. The tests that open no store and touch no files
// (the not-started error, the CLI parser) are in tests/manager_tests.rs.
// Payload tests that reach FDC labels or facts are unit tests in src/manager/tests.rs (manager::tests).
//
// The tests are split by behaviour into `manager_tests/`; `support.rs` holds their shared setup.

mod support;
mod cli_tests;
mod config_tests;
mod daemon_proxy_tests;
mod lifecycle_tests;
mod payload_tests;
mod retention_tests;
mod status_tests;
