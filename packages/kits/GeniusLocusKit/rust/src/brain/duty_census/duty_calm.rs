use substrate_types::hlc::HLC;

#[derive(Debug, Clone, PartialEq)]
pub struct DutyCalm {
    pub settled_cursor: Option<HLC>,
    pub settled_counter: i64,
    pub no_progress_passes: u32,
    pub next_attempt_at_millis: Option<i64>,
}
