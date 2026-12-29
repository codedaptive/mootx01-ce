use std::collections::HashMap;

use super::{ContentLength, HTTPHeadRefusal, HTTPRequest};

impl HTTPRequest {
    pub(crate) fn parse_headers(
        lines: &[&str],
    ) -> Result<(HashMap<String, String>, i64), HTTPHeadRefusal> {
        let mut headers = HashMap::new();
        let mut content_length: Option<i64> = None;
        for line in lines {
            if line.is_empty() {
                break;
            }
            if line.starts_with(&Self::HEADER_OWS[..]) {
                return Err(HTTPHeadRefusal::ObsFold);
            }
            let Some((raw_name, raw_value)) = line.split_once(':') else {
                continue;
            };
            if !Self::is_field_name_token(raw_name) {
                return Err(HTTPHeadRefusal::InvalidFieldName);
            }
            let value = raw_value.trim_matches(&Self::HEADER_OWS[..]);
            let name: String = raw_name.chars().map(Self::ascii_lowercased).collect();
            if name == "content-length" {
                content_length = Some(repeated_content_length(content_length, value)?);
            }
            headers.insert(name, value.to_string());
        }
        Ok((headers, content_length.unwrap_or(0)))
    }
}

fn repeated_content_length(earlier: Option<i64>, value: &str) -> Result<i64, HTTPHeadRefusal> {
    let ContentLength::Length(length) = ContentLength::parse(Some(value)) else {
        return Err(HTTPHeadRefusal::InvalidContentLength);
    };
    match earlier {
        Some(previous) if previous != length => Err(HTTPHeadRefusal::DifferingContentLength),
        _ => Ok(length),
    }
}
