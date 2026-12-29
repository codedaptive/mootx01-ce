use std::collections::HashMap;

/// The process environment as a map, read without panicking on a variable that is not
/// valid UTF-8.
///
/// `std::env::vars` panics on such a variable, and the panic message prints the raw value
/// to stderr: the binary would stop without its fatal line, and a private path or secret
/// held in any variable, even one moot-mgr never reads, would reach stderr unredacted. So
/// the environment is read with `std::env::vars_os` and each key and value converted with
/// `to_string_lossy`: every invalid sequence becomes U+FFFD. A variable moot-mgr reads that
/// is not valid UTF-8 therefore resolves to its lossy spelling (which may name an existing
/// folder, or fail numeric parsing and fall back to its default), and the process
/// carries on to its normal success or fatal line. Both `ManagerConfig::from_environment`
/// and `ResidentHostConfig::from_environment` read through this.
pub(crate) fn environment_map() -> HashMap<String, String> {
    std::env::vars_os()
        .map(|(key, value)| {
            (key.to_string_lossy().into_owned(), value.to_string_lossy().into_owned())
        })
        .collect()
}
