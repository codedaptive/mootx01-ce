pub(crate) mod socket_pair;
mod header_cap_tests;
#[cfg(target_vendor = "apple")]
mod no_sig_pipe_tests;
mod raw_socket_wire_tests;
