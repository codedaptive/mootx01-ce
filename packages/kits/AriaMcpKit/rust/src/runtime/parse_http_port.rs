use super::{HttpPortRefusal, HttpPortSetting};

/// Parses `MOOTX01_HTTP_PORT`: absent or empty means unset; otherwise only ASCII digits in 0–65535 are accepted.
pub fn parse_http_port(banner: &str, raw: Option<&str>) -> HttpPortSetting {
    let value = match raw {
        None | Some("") => return HttpPortSetting::Unset,
        Some(value) => value,
    };
    if value.bytes().all(|byte| byte.is_ascii_digit()) {
        if let Ok(port) = value.parse::<u16>() {
            return HttpPortSetting::Port(port);
        }
    }
    HttpPortSetting::Refused(HttpPortRefusal { banner: banner.into(), value: value.into() })
}
