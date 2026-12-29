// codechi:test zit
use std::io::{BufRead, BufReader, Cursor, Read};

use super::read_answer_line;
use crate::test_support::FailingReader;

#[test]
fn read_answer_line_reads_one_line() {
    let rows: [(&str, Box<dyn BufRead>, &[&str]); 8] = [
        ("plain line", Box::new(Cursor::new(b"yes\n".to_vec())), &["yes\n"]),
        ("consumes one line per call", Box::new(Cursor::new(b"a\nb\n".to_vec())), &["a\n", "b\n"]),
        ("EOF reads empty", Box::new(Cursor::new(Vec::new())), &[""]),
        ("non-UTF-8 byte becomes U+FFFD", Box::new(Cursor::new(b"\xffy\n".to_vec())), &["\u{FFFD}y\n"]),
        ("read error reads empty", Box::new(BufReader::new(FailingReader)), &[""]),
        ("read error after a good line", Box::new(BufReader::new(Cursor::new(b"1\n".to_vec()).chain(FailingReader))),
            &["1\n", ""]),
        ("yes then read error reads empty", Box::new(BufReader::new(Cursor::new(b"yes".to_vec()).chain(FailingReader))),
            &[""]),
        ("yes then EOF reads yes", Box::new(Cursor::new(b"yes".to_vec())), &["yes"]),
    ];
    for (name, mut input, expected) in rows {
        let read: Vec<String> = expected.iter().map(|_| read_answer_line(&mut input)).collect();
        assert_eq!(read, expected, "{name}");
    }
}
