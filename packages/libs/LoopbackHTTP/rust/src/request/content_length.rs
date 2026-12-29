use super::HTTPRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentLength {
    Absent,
    Length(i64),
    Invalid,
}

impl ContentLength {
    pub fn parse(value: Option<&str>) -> ContentLength {
        let Some(value) = value else {
            return ContentLength::Absent;
        };
        let digits = value.trim_matches(&HTTPRequest::HEADER_OWS[..]);
        if digits.is_empty() {
            return ContentLength::Invalid;
        }
        let mut length: i64 = 0;
        for c in digits.chars() {
            let Some(next) = c
                .to_digit(10)
                .and_then(|digit| length.checked_mul(10)?.checked_add(i64::from(digit)))
            else {
                return ContentLength::Invalid;
            };
            length = next;
        }
        ContentLength::Length(length)
    }
}
