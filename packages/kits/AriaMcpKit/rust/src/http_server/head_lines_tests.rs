// codechi:test zut
use super::head_lines::head_lines;

#[test]
fn head_lines_enforces_header_grammar() {
    let cases = [
        (
            "plain head keeps raw values",
            "GET /path HTTP/1.1\r\nHost: localhost\r\nX-Count: 2\r\n\r\n",
            Some((
                "GET /path HTTP/1.1",
                vec![("Host", " localhost"), ("X-Count", " 2")],
            )),
        ),
        (
            "mixed-case name is unchanged",
            "GET / HTTP/1.1\r\nX-MiXeD: value\r\n\r\n",
            Some(("GET / HTTP/1.1", vec![("X-MiXeD", " value")])),
        ),
        (
            "token punctuation is accepted",
            "GET / HTTP/1.1\r\n!#$%&'*+-.^_`|~09AZaz: v\r\n\r\n",
            Some((
                "GET / HTTP/1.1",
                vec![("!#$%&'*+-.^_`|~09AZaz", " v")],
            )),
        ),
        (
            "no-colon line is skipped",
            "GET / HTTP/1.1\r\nignored\r\nHost: localhost\r\n\r\n",
            Some(("GET / HTTP/1.1", vec![("Host", " localhost")])),
        ),
        (
            "first empty line stops parsing",
            "GET / HTTP/1.1\r\nA: one\r\n\r\nB: two\r\n\r\n",
            Some(("GET / HTTP/1.1", vec![("A", " one")])),
        ),
        (
            "bare LF",
            "GET / HTTP/1.1\r\nX: one\nY: two\r\n\r\n",
            None,
        ),
        (
            "bare CR",
            "GET / HTTP/1.1\r\nX: one\rY: two\r\n\r\n",
            None,
        ),
        (
            "bare LF in request line",
            "GET /\nHTTP/1.1\r\nHost: localhost\r\n\r\n",
            None,
        ),
        (
            "bare CR in request line",
            "GET /\rHTTP/1.1\r\nHost: localhost\r\n\r\n",
            None,
        ),
        (
            "obs-fold with colon",
            "GET / HTTP/1.1\r\n X: value\r\n\r\n",
            None,
        ),
        (
            "obs-fold without colon",
            "GET / HTTP/1.1\r\n\tcontinued\r\n\r\n",
            None,
        ),
        ("empty name", "GET / HTTP/1.1\r\n: value\r\n\r\n", None),
        (
            "space before colon",
            "GET / HTTP/1.1\r\nX : value\r\n\r\n",
            None,
        ),
        (
            "tab before colon",
            "GET / HTTP/1.1\r\nX\t: value\r\n\r\n",
            None,
        ),
        (
            "at sign in name",
            "GET / HTTP/1.1\r\nX@A: value\r\n\r\n",
            None,
        ),
        (
            "parentheses in name",
            "GET / HTTP/1.1\r\nX(A): value\r\n\r\n",
            None,
        ),
        (
            "Kelvin sign in name",
            "GET / HTTP/1.1\r\nX\u{212a}: value\r\n\r\n",
            None,
        ),
        (
            "nonbreaking space starts name",
            "GET / HTTP/1.1\r\n\u{00a0}X: value\r\n\r\n",
            None,
        ),
    ];

    let mut mismatches = Vec::new();
    for (name, input, expected) in cases {
        let actual = head_lines(input);
        if actual != expected {
            mismatches.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
