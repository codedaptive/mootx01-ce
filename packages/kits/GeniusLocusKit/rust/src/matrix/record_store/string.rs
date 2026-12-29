// matrix/record_store/string.rs — reads a required text column from a row's
// values.

use persistence_kit::*;

use crate::matrix::record_store::helpers::{corrupt, Values};
use crate::matrix::record_store::MatrixRecordError;

pub fn string(v: &Values, key: &str) -> Result<String, MatrixRecordError> {
    match v.get(key) {
        Some(TypedValue::Text(s)) => Ok(s.clone()),
        _ => Err(corrupt(format!("invalid {key}"))),
    }
}
