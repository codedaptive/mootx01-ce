//! `port_file_text`: what a lane listener's port file holds.

/// The port as decimal digits and a newline, the form moot-mgr reads.
pub(super) fn port_file_text(port: u16) -> String {
    format!("{port}\n")
}

#[cfg(test)] #[path = "port_file_text_tests.rs"] mod tests;
