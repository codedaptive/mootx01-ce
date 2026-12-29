use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CanonicalTemporalPrecision {
    Day,
    Minute,
    Second,
    MonthDay,
    Month,
    Year,
}
