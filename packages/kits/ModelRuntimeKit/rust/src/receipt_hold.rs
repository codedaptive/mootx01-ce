use std::time::Duration;

#[cfg(test)]
mod tests;

pub fn duration(text: Option<&str>) -> Option<Duration> {
    let text = text?;
    let (whole, fraction) = text.split_once('.').map_or((text, None), |(whole, fraction)| (whole, Some(fraction)));
    if !digits(whole) || fraction.is_some_and(|fraction| !digits(fraction)) {
        return None;
    }
    let fraction = fraction.unwrap_or_default().as_bytes();
    let significant = whole.trim_start_matches('0');
    if significant.len() > 3 {
        return None;
    }
    let seconds = significant.bytes().fold(0u64, |acc, b| acc * 10 + u64::from(b - b'0'));
    if seconds > 600 || (seconds == 600 && fraction.iter().any(|&b| b != b'0')) {
        return None;
    }
    let nanos = (0..9).fold(0u32, |acc, i| acc * 10 + fraction.get(i).map_or(0, |&b| u32::from(b - b'0')));
    (seconds != 0 || nanos != 0).then(|| Duration::new(seconds, nanos))
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}
