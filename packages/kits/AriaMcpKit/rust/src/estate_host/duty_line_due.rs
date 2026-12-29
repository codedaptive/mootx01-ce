pub(crate) fn duty_line_due(last_remaining: Option<usize>, made_progress: bool, remaining: usize) -> bool {
    made_progress || last_remaining != Some(remaining)
}
