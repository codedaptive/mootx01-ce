use serving_lib::JsonValue;

use super::state::State;
use super::{parse_bound, EventWindow, InvalidWindow, END_KEY, START_KEY};

pub(super) fn parse(start: Option<&JsonValue>, end: Option<&JsonValue>) -> State {
    if start.is_none() && end.is_none() { return State::Absent; }
    let lower = match bound(start, START_KEY, false) { Ok(v) => v, Err(e) => return State::Invalid(e) };
    let upper = match bound(end, END_KEY, true) { Ok(v) => v, Err(e) => return State::Invalid(e) };
    if let (Some(l), Some(u)) = (lower, upper) {
        if l > u {
            return State::Invalid(InvalidWindow {
                path: START_KEY,
                message: "start_date must not be after end_date.".to_owned(),
            });
        }
    }
    State::Window(EventWindow { start_millis: lower, end_millis: upper })
}

fn bound(raw: Option<&JsonValue>, key: &'static str, end_of_day: bool) -> Result<Option<i64>, InvalidWindow> {
    let Some(raw) = raw else { return Ok(None) };
    raw.as_str()
        .and_then(|text| parse_bound(text, end_of_day))
        .map(Some)
        .ok_or_else(|| InvalidWindow {
            path: key,
            message: format!("{key} must be an ISO-8601 date (YYYY-MM-DD) or instant (YYYY-MM-DDTHH:MM:SSZ)."),
        })
}
