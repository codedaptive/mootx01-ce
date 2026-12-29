// codechi:test zut
//! The key contract's refusals: every malformed key exits 2 with the one fixed stderr
//! line, before the export runs and before the destination is created.

#[cfg(unix)]
use std::ffi::OsStr;
use std::path::Path;
use std::process::Output;

use super::support::{expect_no_breaches, plaintext_source, run_convert, text, Scratch};

/// The one stderr line a malformed key produces. The bytes are exact: one line,
/// one trailing newline, no panic text, no SQL, and no echo of the key.
const REFUSAL: &str = "convert: key-hex must be 64 hex digits (0-9, a-f, A-F)\n";

/// Exit status for a refused key. It is distinct from 1 (an export failure) and
/// from 101 (a Rust panic), so a refusal cannot be mistaken for either.
const REFUSAL_EXIT: i32 = 2;

/// A labelled key for a refusal table.
fn vector(label: impl Into<String>, key: impl Into<String>) -> (String, String) {
    (label.into(), key.into())
}

/// Every way one refused key can break the contract, one entry per breach. An
/// empty list means the run complied: exit 2, the fixed stderr line exactly, no
/// panic text, empty stdout, and no destination file. Each entry names its
/// vector, so one failing run lists every vector that broke.
fn refusal_breaches(label: &str, out: &Output, dest: &Path) -> Vec<String> {
    let mut breaches = Vec::new();
    let stderr = text(&out.stderr);
    if out.status.code() != Some(REFUSAL_EXIT) {
        breaches.push(format!(
            "{label}: exit {:?}, want Some({REFUSAL_EXIT})",
            out.status.code()
        ));
    }
    if stderr != REFUSAL {
        breaches.push(format!("{label}: stderr {stderr:?}, want {REFUSAL:?}"));
    }
    if stderr.contains("panicked") {
        breaches.push(format!("{label}: stderr shows a panic: {stderr:?}"));
    }
    if !out.stdout.is_empty() {
        breaches.push(format!(
            "{label}: stdout {:?}, want empty",
            text(&out.stdout)
        ));
    }
    if dest.exists() {
        breaches.push(format!("{label}: destination {} was created", dest.display()));
    }
    breaches
}

/// Refuses each labelled key against its own numbered destination and gathers
/// every breach. Separate destinations mean a breach for one vector cannot hide
/// another.
fn refuse_all(scratch: &Scratch, source: &Path, vectors: &[(String, String)]) -> Vec<String> {
    vectors
        .iter()
        .enumerate()
        .flat_map(|(i, (label, key))| {
            let dest = scratch.path().join(format!("refused-{i}.sqlite"));
            let out = run_convert(source, &dest, key);
            refusal_breaches(label, &out, &dest)
        })
        .collect()
}

/// A key of no bytes is refused with the fixed line. It is the shortest
/// malformed key, and the refusal must come before any export runs.
#[test]
fn refuses_an_empty_key() {
    let scratch = Scratch::new("refuses-empty");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let vectors = [vector("empty key", "")];
    expect_no_breaches(refuse_all(&scratch, &source, &vectors));
}

/// Odd-length keys are refused whatever their length: 1, 63 and 65 digits each
/// exit 2 with the fixed line. An odd length must not slice past the end of the
/// key, so the run must not panic.
#[test]
fn refuses_odd_length_keys() {
    let scratch = Scratch::new("refuses-odd");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let vectors = [
        vector("1 char 'a'", "a".repeat(1)),
        vector("63 chars 'a'", "a".repeat(63)),
        vector("65 chars 'a'", "a".repeat(65)),
    ];
    expect_no_breaches(refuse_all(&scratch, &source, &vectors));
}

/// Even-length keys that are not 64 digits are refused: a 2-digit key is short,
/// and 66- and 128-digit keys are long. The fixed line and the absent destination
/// show that each refusal is the key check's, not a failure of the export.
#[test]
fn refuses_even_length_keys_of_the_wrong_size() {
    let scratch = Scratch::new("refuses-wrong-size");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let vectors = [
        vector("2 chars 'ab'", "ab"),
        vector("66 chars 'a'", "a".repeat(66)),
        vector("128 chars 'a'", "a".repeat(128)),
    ];
    expect_no_breaches(refuse_all(&scratch, &source, &vectors));
}

/// A 64-character key whose last character is not a hex digit is refused. Only
/// the final pair is bad, so a check that inspects the first pairs alone, or
/// that checks only the length, would pass it. The table covers `z`, `g`, `+`
/// and a space.
#[test]
fn refuses_a_64_char_key_with_a_non_hex_final_character() {
    let scratch = Scratch::new("refuses-non-hex-final");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let vectors: Vec<(String, String)> = ['z', 'g', '+', ' ']
        .into_iter()
        .map(|c| vector(format!("last char {c:?}"), format!("{}{c}", "a".repeat(63))))
        .collect();
    expect_no_breaches(refuse_all(&scratch, &source, &vectors));
}

/// Keys of 64 bytes that are not 64 ASCII hex digits are refused. `é` is two
/// bytes and not a hex digit. Both keys below are 64 bytes long, so a length
/// check in bytes admits them, and only the digit check refuses them.
#[test]
fn refuses_multibyte_keys_of_64_bytes() {
    let scratch = Scratch::new("refuses-multibyte");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let vectors = [
        vector("64 bytes, é x32", "é".repeat(32)),
        vector("64 bytes, é x31 then 00", format!("{}00", "é".repeat(31))),
    ];
    expect_no_breaches(refuse_all(&scratch, &source, &vectors));
}

/// A key argument that is not valid UTF-8 is refused with the fixed line. The
/// argument reaches the binary as raw bytes. `std::env::args` panics on such an
/// argument and quotes it in the panic text, so this is the vector that fails if
/// `convert` reads its arguments as `String`. The first vector is all `0xFF`. The
/// second has 62 valid hex digits before `0xFF 0xFE`, so only the trailing bytes
/// make it invalid. Unix only: `OsStrExt` is how a raw argument is built here.
#[cfg(unix)]
#[test]
fn refuses_a_non_utf8_key_argument() {
    use std::os::unix::ffi::OsStrExt;

    let scratch = Scratch::new("refuses-non-utf8");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let mut hex_then_bytes = vec![b'a'; 62];
    hex_then_bytes.extend_from_slice(&[0xff, 0xfe]);
    let vectors: [(&str, Vec<u8>); 2] = [
        ("64 bytes of 0xFF", vec![0xff; 64]),
        ("62 hex digits then 0xFF 0xFE", hex_then_bytes),
    ];
    let mut breaches = Vec::new();
    for (i, (label, key)) in vectors.iter().enumerate() {
        let dest = scratch.path().join(format!("refused-{i}.sqlite"));
        let out = run_convert(&source, &dest, OsStr::from_bytes(key));
        breaches.extend(refusal_breaches(label, &out, &dest));
    }
    expect_no_breaches(breaches);
}
