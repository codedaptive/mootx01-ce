use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstateTimingData {
    pub since_ms: i64,
    pub watermark_ms: i64,
    pub truncated: bool,
}
