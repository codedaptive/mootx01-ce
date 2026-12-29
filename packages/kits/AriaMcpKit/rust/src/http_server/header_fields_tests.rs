// codechi:test zit
use super::head_lines::head_lines;
use super::header_fields::HeaderFields;

// Twin: Swift `headerValueTrimsOnlySPAndHTAB` (HTTPServer+LegacyCollapsedRequestTests.swift).

fn padded_head(pad: &str) -> String {
    format!(
        "GET / HTTP/1.1\r\nHost: {pad}localhost:4242{pad}\r\n\
         Origin: {pad}http://localhost:4242{pad}\r\nAccept: {pad}text/event-stream{pad}\r\n\r\n"
    )
}

fn fields(host: &str, origin: &str, accept: &str) -> HeaderFields {
    HeaderFields {
        host: Some(host.to_owned()),
        origin: Some(origin.to_owned()),
        accept: Some(accept.to_owned()),
    }
}

#[test]
fn header_value_trims_only_sp_and_htab() {
    let cases: [(&str, String, HeaderFields); 7] = [
        (
            "SP and HTAB",
            padded_head(" \t"),
            fields("localhost:4242", "http://localhost:4242", "text/event-stream"),
        ),
        (
            "NBSP",
            padded_head("\u{00A0}"),
            fields(
                "\u{00A0}localhost:4242\u{00A0}",
                "\u{00A0}http://localhost:4242\u{00A0}",
                "\u{00A0}text/event-stream\u{00A0}",
            ),
        ),
        (
            "U+3000",
            padded_head("\u{3000}"),
            fields(
                "\u{3000}localhost:4242\u{3000}",
                "\u{3000}http://localhost:4242\u{3000}",
                "\u{3000}text/event-stream\u{3000}",
            ),
        ),
        (
            "VT",
            padded_head("\u{000B}"),
            fields(
                "\u{000B}localhost:4242\u{000B}",
                "\u{000B}http://localhost:4242\u{000B}",
                "\u{000B}text/event-stream\u{000B}",
            ),
        ),
        (
            "FF",
            padded_head("\u{000C}"),
            fields(
                "\u{000C}localhost:4242\u{000C}",
                "\u{000C}http://localhost:4242\u{000C}",
                "\u{000C}text/event-stream\u{000C}",
            ),
        ),
        (
            "SP and HTAB around NBSP-padded value",
            "GET / HTTP/1.1\r\nHost: \t\u{00A0}localhost\u{00A0}\t \r\n\r\n".to_owned(),
            HeaderFields {
                host: Some("\u{00A0}localhost\u{00A0}".to_owned()),
                ..HeaderFields::default()
            },
        ),
        (
            "name case ignored, last wins",
            "GET / HTTP/1.1\r\nHOST: first\r\noRiGiN: http://first\r\naccept: text/plain\r\n\
             host: last\r\nORIGIN: http://last\r\nAcCePt: application/json\r\n\r\n"
                .to_owned(),
            fields("last", "http://last", "application/json"),
        ),
    ];
    for (row, raw, expected) in cases {
        let (_, headers) = head_lines(&raw).expect(row);
        assert_eq!(HeaderFields::from_pairs(&headers), expected, "row: {row}");
    }
}
