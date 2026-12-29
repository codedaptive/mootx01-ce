/// Maximum bytes of SQLite column text materialized across the whole
/// import.
///
/// 1 GiB against a measured 40,700,592 bytes — a 26.4x factor. This is
/// the cap that actually bounds memory: the row count alone does not,
/// because one row may carry an arbitrarily large text or blob value.
pub const MAX_MATERIALIZED_BYTES: usize = 1_073_741_824;
