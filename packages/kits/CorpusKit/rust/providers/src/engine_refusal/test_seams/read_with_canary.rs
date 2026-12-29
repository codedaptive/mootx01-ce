use std::time::Instant;

pub fn read_with_canary(started: Instant) -> Result<Vec<String>, String> {
    super::super::read_with_canary(started)
}
