//! `RecallTraceJobRow`: one trace row of a queued `RecallTraceJob`.

/// One queued trace row: every field of `RecallTraceItem`, under the JSON keys
/// the Swift twin `RecallTraceJob.Row` uses.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
pub struct RecallTraceJobRow {
    /// The trace row's id (a v4 UUID).
    pub id: String,
    /// The recalled drawer's id.
    pub target: String,
    #[serde(deserialize_with = "iso8601_text")]
    pub recalled_at: String,
    /// The hit's final score.
    pub score: Option<f64>,
    /// Bit 0 = used; always 0 when queued.
    pub operational_bitmap: i64,
    /// The request's door.
    pub door: Option<String>,
    /// The request's composition, or `<mode>/<scoring>`.
    pub composition: Option<String>,
    /// The hit's packed lane ranks.
    pub lane_ranks: Option<String>,
}

fn iso8601_text<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let text = <String as serde::Deserialize>::deserialize(deserializer)?;
    if persistence_kit::timestamp::parse_iso8601(&text).is_none() {
        return Err(serde::de::Error::custom(format!("recalled_at {text:?} is not ISO8601")));
    }
    Ok(text)
}

#[cfg(test)]
#[path = "recall_trace_job_row_tests.rs"] mod tests;
