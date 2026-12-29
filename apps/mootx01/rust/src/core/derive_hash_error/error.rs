//! `DeriveHashError` as a `std::error::Error`.

use super::DeriveHashError;

impl std::error::Error for DeriveHashError {}
