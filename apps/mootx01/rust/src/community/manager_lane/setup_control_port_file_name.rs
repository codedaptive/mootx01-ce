//! `SETUP_CONTROL_PORT_FILE_NAME`: the setup-control port's port file.

/// The file, in the configuration directory beside `manager-lane.port`, that
/// holds the setup-control port as decimal digits and a newline. It holds
/// no secret; `mootx01 manager-lane setup` reads it to find the port.
pub const SETUP_CONTROL_PORT_FILE_NAME: &str = "manager-lane-setup.port";

#[cfg(test)] #[path = "setup_control_port_file_name_tests.rs"] mod tests;
