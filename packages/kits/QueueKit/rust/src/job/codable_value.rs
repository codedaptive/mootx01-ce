// CodableValue: one extension value.

use serde_json::Value;

/// An extension value: any JSON value (null, bool, number, string, array, object).
pub type CodableValue = Value;
