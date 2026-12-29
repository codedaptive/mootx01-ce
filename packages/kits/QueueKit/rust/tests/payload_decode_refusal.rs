// codechi:test rit
// QUEUEKIT_SPEC § 6 (Decode), I-6: a job file whose "payload" string is not
// base64url is refused with `DecodingFailed`, never read as an empty payload.
// The cases are the shared fixture Tests/QueueKitTests/Fixtures/
// payload_base64url_cases.tsv.

use std::fs;
use std::path::PathBuf;

use queuekit::job::decode_job;
use queuekit::{
    base64url_decode, encode_job, FilesystemBackend, Job, QueueBackend, QueueError, StreamId,
};
use serde_json::Value;

use crate::filesystem_support::{make_dir, named_job};

/// One fixture row: `expected` is None when the decode must be refused.
struct Case {
    name: String,
    input: String,
    expected: Option<Vec<u8>>,
}

fn cases() -> Vec<Case> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/QueueKitTests/Fixtures/payload_base64url_cases.tsv");
    let text = fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {path:?}"));
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 3, "fixture row needs 3 fields: {line}");
            let expected = if f[2] == "REFUSED" {
                None
            } else {
                Some((0..f[2].len()).step_by(2)
                    .map(|i| u8::from_str_radix(&f[2][i..i + 2], 16).unwrap())
                    .collect())
            };
            Case { name: f[0].to_string(), input: f[1].to_string(), expected }
        })
        .collect()
}

/// A job file's bytes with `payload` replaced, edited through serde_json from
/// a valid encoding (never by text substitution).
fn wire(job: &Job, payload: &str) -> Vec<u8> {
    let mut v: Value = serde_json::from_slice(&encode_job(job)).unwrap();
    v["payload"] = Value::String(payload.to_string());
    serde_json::to_vec(&v).unwrap()
}

#[test]
fn base64url_decode_matches_the_shared_fixture() {
    let rows = cases();
    assert_eq!(rows.len(), 19);
    for row in rows {
        assert_eq!(base64url_decode(&row.input), row.expected, "case {}", row.name);
    }
}

#[test]
fn decode_job_refuses_an_undecodable_payload_with_decoding_failed() {
    for row in cases() {
        let bytes = wire(&named_job("s", "j1", 1, b"p"), &row.input);
        match (&row.expected, decode_job(&bytes)) {
            (Some(expected), Ok(j)) => assert_eq!(&j.payload, expected, "case {}", row.name),
            (None, Err(e)) => assert!(
                matches!(QueueError::from(e), QueueError::DecodingFailed(_)),
                "case {}", row.name),
            (Some(_), Err(e)) => panic!("case {}: refused an accepted payload: {e}", row.name),
            (None, Ok(j)) => panic!("case {}: read as {:?}, must be refused", row.name, j.payload),
        }
    }
}

fn files_in(root: &PathBuf, sub: &str) -> Vec<String> {
    fs::read_dir(root.join(sub)).map(|d| d.filter_map(Result::ok)
        .filter_map(|e| e.file_name().into_string().ok()).collect()).unwrap_or_default()
}

/// Write a good and a bad-payload job into new/.
fn seed(root: &PathBuf, backend: &FilesystemBackend, bad_payload: &str) {
    let good = named_job("s", "good", 1, b"p");
    let bad = named_job("s", "bad", 2, b"p");
    backend.write(&good).unwrap();
    backend.write(&bad).unwrap();
    let name = files_in(root, "new").into_iter().find(|n| n.contains("bad")).unwrap();
    fs::write(root.join("new").join(name), wire(&bad, bad_payload)).unwrap();
}

/// The all-streams drain claims the bad file, refuses it and retires it to
/// done/ (B-6): never handed out, and a second drain does not see it.
#[test]
fn drain_retires_a_bad_payload_job_and_never_hands_it_out() {
    let r = make_dir("all");
    let backend = FilesystemBackend::new(&r, 1).unwrap();
    seed(&r, &backend, "c$A");
    let first = backend.drain_available(100_000).unwrap();
    assert_eq!(first.iter().map(|(j, _)| j.id.0.clone()).collect::<Vec<_>>(), vec!["good"]);
    assert!(files_in(&r, "done").iter().any(|n| n.contains("bad")));
    assert!(!files_in(&r, "cur").iter().any(|n| n.contains("bad")));
    assert!(backend.drain_available(100_000).unwrap().is_empty());
    let _ = fs::remove_dir_all(&r);
}

/// The stream-scoped drain does the same for a bad file of its stream.
#[test]
fn stream_drain_retires_a_bad_payload_job_and_never_hands_it_out() {
    let r = make_dir("stream");
    let backend = FilesystemBackend::new(&r, 1).unwrap();
    seed(&r, &backend, "cA=A");
    let s = StreamId("s".to_string());
    let first = backend.drain_available_for_stream(&s, 100_000).unwrap();
    assert_eq!(first.iter().map(|(j, _)| j.id.0.clone()).collect::<Vec<_>>(), vec!["good"]);
    assert!(files_in(&r, "done").iter().any(|n| n.contains("bad")));
    assert!(!files_in(&r, "new").iter().any(|n| n.contains("bad")));
    assert!(backend.drain_available_for_stream(&s, 100_000).unwrap().is_empty());
    let _ = fs::remove_dir_all(&r);
}

// ---------------------------------------------------------------------------
// QUEUEKIT_SPEC C-8, C-9: integer fields and JSON forms. The shared fixtures
// are Tests/QueueKitTests/Fixtures/integer_field_number_forms.tsv (Rust column)
// and json_forms.tsv (job rows; Rust has no signal decoder).
// ---------------------------------------------------------------------------

fn fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/QueueKitTests/Fixtures").join(name);
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("missing {path:?}"))
}

/// A job file whose priority is the number `raw` as written. Built by
/// literal substitution because serde_json cannot write 1e2 or 1.0.
fn with_priority(raw: &str) -> Vec<u8> {
    let text = String::from_utf8(encode_job(&named_job("s", "j1", 1, b"p"))).unwrap();
    assert!(text.contains(r#""priority":50"#));
    text.replace(r#""priority":50"#, &format!(r#""priority":{raw}"#)).into_bytes()
}

#[test]
fn integer_field_reads_the_shared_number_forms() {
    let text = fixture("integer_field_number_forms.tsv");
    let rows: Vec<Vec<&str>> = text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
        .collect();
    assert_eq!(rows.len(), 37);
    for row in rows {
        let (name, raw, swift, rust) = (row[0], row[1], row[2], row[3]);
        assert_eq!(rust, swift, "case {name}");
        assert_eq!(rust, row[4], "case {name}");
        let read = decode_job(&with_priority(raw)).ok().map(|j| j.priority.to_string());
        assert_eq!(read.as_deref().unwrap_or("REFUSED"), rust, "case {name}");
    }
}

#[test]
fn an_out_of_range_hlc_field_is_refused_not_truncated() {
    let base = String::from_utf8(encode_job(&named_job("s", "j1", 1, b"p"))).unwrap();
    for (from, to) in [
        (r#""node_id":1"#, r#""node_id":4294967296"#),
        (r#""node_id":1"#, r#""node_id":-1"#),
        (r#""logical_count":0"#, r#""logical_count":2147483648"#),
        (r#""physical_time":1"#, r#""physical_time":9223372036854775808"#),
    ] {
        assert!(decode_job(base.replace(from, to).as_bytes()).is_err(), "{to}");
    }
    let max = decode_job(base.replace(r#""node_id":1"#, r#""node_id":4294967295"#).as_bytes()).unwrap();
    assert_eq!(max.submitted_at.node_id, -1);
    let big = decode_job(&with_priority("9223372036854775807")).unwrap();
    assert_eq!(big.priority, i64::MAX);
}

/// The file's bytes: "{BOM}" is U+FEFF, and a text beginning "{UTF16LE}" /
/// "{UTF16BE}" is the rest encoded as UTF-16; any other text is UTF-8.
fn file_bytes(text: &str) -> Vec<u8> {
    let t = text.replace("{BOM}", "\u{FEFF}");
    if let Some(rest) = t.strip_prefix("{UTF16LE}") {
        return rest.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    }
    if let Some(rest) = t.strip_prefix("{UTF16BE}") {
        return rest.encode_utf16().flat_map(|u| u.to_be_bytes()).collect();
    }
    t.into_bytes()
}

/// "{NEST:N}" stands for N "[" then N "]"; "{ZEROS:N}" for N "0".
fn expand_nest(s: &str) -> String {
    let mut out = s.to_string();
    while let Some(open) = out.find("{ZEROS:") {
        let close = open + out[open..].find('}').unwrap();
        let n: usize = out[open + 7..close].parse().unwrap();
        out.replace_range(open..=close, &"0".repeat(n));
    }
    while let Some(open) = out.find("{NEST:") {
        let close = open + out[open..].find('}').unwrap();
        let n: usize = out[open + 6..close].parse().unwrap();
        out.replace_range(open..=close, &format!("{}{}", "[".repeat(n), "]".repeat(n)));
    }
    out
}

#[test]
fn job_files_read_the_shared_json_forms() {
    let text = fixture("json_forms.tsv");
    let mut base = String::new();
    let mut checked = 0;
    for line in text.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 5, "fixture row needs 5 fields: {line}");
        let (name, target, from, with, expected) = (f[0], f[1], f[2], f[3], expand_nest(f[4]));
        if target != "job" {
            continue;
        }
        let file = if from == "-" {
            base = with.to_string();
            base.clone()
        } else {
            assert_eq!(base.matches(from).count(), 1, "{name}: replace text once");
            base.replace(from, &expand_nest(with))
        };
        checked += 1;
        let read = decode_job(&file_bytes(&file));
        if expected == "REFUSED" {
            assert!(read.is_err(), "case {name} must be refused");
            continue;
        }
        let job = read.unwrap_or_else(|e| panic!("case {name}: {e}"));
        let (field, value) = expected.split_once('=').unwrap();
        match field {
            "stream_id" => assert_eq!(job.stream_id.0, value, "case {name}"),
            "id" => assert_eq!(job.id.0, value, "case {name}"),
            "priority" => assert_eq!(job.priority.to_string(), value, "case {name}"),
            "node_id" => assert_eq!(job.submitted_at.node_id.to_string(), value, "case {name}"),
            "payload" => assert_eq!(
                job.payload.iter().map(|b| format!("{b:02x}")).collect::<String>(), value, "case {name}"),
            "ext" => {
                let want: Value = serde_json::from_str(value).unwrap();
                assert_eq!(Value::Object(job.extensions), want, "case {name}");
            }
            f if f.starts_with("ext.") => {
                let got = &job.extensions[&f[4..]];
                let want: f64 = value.strip_prefix("float:").unwrap().parse().unwrap();
                assert!(got.is_f64() && got.as_f64() == Some(want), "case {name}: {got}");
            }
            other => panic!("case {name}: unknown field {other}"),
        }
    }
    assert_eq!(checked, 109);
    assert_eq!(file_bytes("{UTF16LE}{BOM}{")[..4], [0xFF, 0xFE, 0x7B, 0x00]);
    assert_eq!(file_bytes("{UTF16BE}{")[..], [0x00, 0x7B]);
}

/// Per QUEUEKIT_SPEC C-9: a byte-order mark, UTF-16 and an encoded surrogate in
/// an unread key are refused.
#[test]
fn a_file_that_is_not_strict_utf8_is_refused() {
    let text = String::from_utf8(encode_job(&named_job("s", "j1", 1, b"p"))).unwrap();
    assert!(decode_job(text.as_bytes()).is_ok());
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend_from_slice(text.as_bytes());
    let utf16: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let mut surrogate = text.replace(r#""extensions":{}"#, r#""extensions":{},"zz":"X""#).into_bytes();
    let at = surrogate.iter().position(|&b| b == b'X').unwrap();
    surrogate.splice(at..=at, [0xED, 0xA0, 0x80]);
    for (label, data) in [("bom", bom), ("utf16", utf16), ("surrogate", surrogate)] {
        assert!(decode_job(&data).is_err(), "{label} must be refused");
    }
}
