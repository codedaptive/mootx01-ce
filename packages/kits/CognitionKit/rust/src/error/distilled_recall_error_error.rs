//! `std::error::Error` for `DistilledRecallError`. No `source()`: `VerbDispatchError`
//! does not implement `Error`.

use super::DistilledRecallError;

impl std::error::Error for DistilledRecallError {}
