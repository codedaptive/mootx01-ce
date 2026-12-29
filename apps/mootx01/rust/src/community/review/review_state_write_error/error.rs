//! `ReviewStateWriteError` as a `std::error::Error`.

use super::ReviewStateWriteError;

impl std::error::Error for ReviewStateWriteError {}
