//! The length of an install key.

/// Length of an install key. Same value as PersistenceKit's private
/// `INSTALL_KEY_LEN` (32); no test checks the two agree.
pub const INSTALL_KEY_BYTE_COUNT: usize = 32;
