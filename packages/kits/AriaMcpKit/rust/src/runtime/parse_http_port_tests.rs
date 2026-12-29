use super::{parse_http_port, HttpPortRefusal, HttpPortSetting};

#[test]
fn parse_http_port_rows() {
    let rows = [
        (None, HttpPortSetting::Unset),
        (Some(""), HttpPortSetting::Unset),
        (Some("8080"), HttpPortSetting::Port(8080)),
        (Some("0"), HttpPortSetting::Port(0)),
        (Some("65535"), HttpPortSetting::Port(65535)),
        (Some("08080"), HttpPortSetting::Port(8080)),
        (Some("65536"), HttpPortSetting::Refused(HttpPortRefusal { banner: "ARIA_MCP".into(), value: "65536".into() })),
        (Some("-1"), HttpPortSetting::Refused(HttpPortRefusal { banner: "ARIA_MCP".into(), value: "-1".into() })),
        (Some("+80"), HttpPortSetting::Refused(HttpPortRefusal { banner: "ARIA_MCP".into(), value: "+80".into() })),
        (Some(" 80"), HttpPortSetting::Refused(HttpPortRefusal { banner: "ARIA_MCP".into(), value: " 80".into() })),
        (Some("abc"), HttpPortSetting::Refused(HttpPortRefusal { banner: "ARIA_MCP".into(), value: "abc".into() })),
        (Some("80a"), HttpPortSetting::Refused(HttpPortRefusal { banner: "ARIA_MCP".into(), value: "80a".into() })),
    ];
    for (raw, expected) in rows {
        assert_eq!(parse_http_port("ARIA_MCP", raw), expected, "input: {raw:?}");
    }
}

#[test]
fn http_port_refusal_message() {
    let rows = [
        ("ARIA_MCP", "bogus", "ARIA_MCP fatal: MOOTX01_HTTP_PORT='bogus' is not a valid TCP port (0–65535)."),
        ("mootx01 serve", "-1", "mootx01 serve fatal: MOOTX01_HTTP_PORT='-1' is not a valid TCP port (0–65535)."),
    ];
    for (banner, value, expected) in rows {
        let refusal = HttpPortRefusal { banner: banner.into(), value: value.into() };
        assert_eq!(refusal.message(), expected, "banner: {banner:?}, value: {value:?}");
    }
}
