//! `run_in_child`: rerun the current lib test alone in a child process.

use std::process::Command;

use super::run_test_child;

pub(crate) fn run_in_child() -> bool {
    let name = std::thread::current().name().expect("named test thread").to_owned();
    if std::env::var("ARIA_LIB_TEST_CHILD").as_deref() == Ok(name.as_str()) {
        return false;
    }
    run_test_child(Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &name, "--nocapture", "--test-threads=1"])
        .env("ARIA_LIB_TEST_CHILD", &name));
    true
}
