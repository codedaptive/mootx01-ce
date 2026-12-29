#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateTiming {
    pub watermark_ms: i64,
    pub truncated: bool,
}
