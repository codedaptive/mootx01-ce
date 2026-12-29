//! `MigrationError` as a `std::error::Error`.

use crate::MigrationError;

impl std::error::Error for MigrationError {}
