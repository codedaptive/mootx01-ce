// codechi:test rit
//! HammingNN cross-port conformance on the shared harness vector.
//!
//! Source: docs/validation/substrate_math_performance/test-harness/vectors/hamming_nn.json
//! (32 cases). The zone fixture Tests/Fixtures/hamming_nn_vectors.txt is a line-format
//! conversion of that JSON. Its header records the source path and the source SHA-256,
//! and it states the wire decoding used here: fingerprint block k is the little-endian
//! u64 of bytes [8k, 8k+8); row ids are the 16 raw id bytes read big-endian as u128.
//!
//! The CRC gate is CRC-32/ISO-HDLC over, per case in order, per hit in order:
//! the 16 id bytes followed by the u32 little-endian distance, with no delimiters.
//!
//! The harness stores the CRC through HexCoding.u32, which writes the four
//! little-endian bytes in order. The stored string is therefore the CRC bytes
//! reversed. The standard CRC value is 0xf115c6ea, and it renders as 0xeac615f1.

use substrate_kernel::hamming_nn;
use substrate_types::fingerprint256::Fingerprint256;

/// Stored `output_crc32` from hamming_nn.json, as the harness renders it.
const STORED_OUTPUT_CRC32: &str = "0xeac615f1";

/// Fixture location relative to this crate. Must exist; the test fails if it does not.
const FIXTURE_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Fixtures/hamming_nn_vectors.txt");

/// One parsed `case` block of the fixture.
struct Case {
    id: String,
    anchor: [u8; 32],
    blocks: u8,
    k: usize,
    candidates: Vec<(u128, [u8; 32])>,
    /// Expected hits, in the fixture's `h` line order (the harness canonical order).
    expected: Vec<(u128, u32)>,
}

/// Table-driven CRC-32/ISO-HDLC (reflected polynomial 0xEDB88320, init and final
/// XOR 0xFFFFFFFF). Kept in the test so the gate has no crate dependency.
const fn build_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut bit = 0;
        while bit < 8 {
            c = if (c & 1) == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            bit += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

static CRC_TABLE: [u32; 256] = build_crc_table();

fn crc32_iso_hdlc(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc = CRC_TABLE[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

fn hex_to_bytes(hex: &str, line_no: usize) -> Vec<u8> {
    assert!(
        hex.len() % 2 == 0,
        "fixture line {line_no}: hex field has odd length {}",
        hex.len()
    );
    hex.as_bytes()
        .chunks(2)
        .map(|pair| {
            let s = std::str::from_utf8(pair).expect("fixture hex is ASCII");
            u8::from_str_radix(s, 16)
                .unwrap_or_else(|e| panic!("fixture line {line_no}: bad hex pair {s:?}: {e}"))
        })
        .collect()
}

fn hex_to_array<const N: usize>(hex: &str, line_no: usize) -> [u8; N] {
    let bytes = hex_to_bytes(hex, line_no);
    assert_eq!(
        bytes.len(),
        N,
        "fixture line {line_no}: expected {N} bytes, got {}",
        bytes.len()
    );
    let mut out = [0u8; N];
    out.copy_from_slice(&bytes);
    out
}

fn hex_lower(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Loads the fixture text. A missing or unreadable file panics with the path, so a
/// missing fixture fails the test and never skips it.
fn load_fixture_text(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| {
        panic!(
            "HammingNN fixture missing or unreadable at {path}: {e}. \
             The zone fixture is required; this test must fail, not skip."
        )
    })
}

/// Parses the record grammar: `case` line, then `c` candidate lines, then `h`
/// expected-hit lines, then `end`. Any other line is an error.
fn parse_fixture(text: &str) -> Vec<Case> {
    let mut cases = Vec::new();
    let mut current: Option<Case> = None;
    for (index, raw) in text.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(' ').collect();
        match fields[0] {
            "case" => {
                assert!(current.is_none(), "fixture line {line_no}: case begins before previous end");
                assert_eq!(fields.len(), 5, "fixture line {line_no}: case needs 5 fields");
                current = Some(Case {
                    id: fields[1].to_string(),
                    anchor: hex_to_array::<32>(fields[2], line_no),
                    blocks: fields[3]
                        .parse::<u8>()
                        .unwrap_or_else(|e| panic!("fixture line {line_no}: blocks: {e}")),
                    k: fields[4]
                        .parse::<usize>()
                        .unwrap_or_else(|e| panic!("fixture line {line_no}: k: {e}")),
                    candidates: Vec::new(),
                    expected: Vec::new(),
                });
            }
            "c" => {
                assert_eq!(fields.len(), 3, "fixture line {line_no}: c needs 3 fields");
                let case = current
                    .as_mut()
                    .unwrap_or_else(|| panic!("fixture line {line_no}: c outside a case"));
                let id = u128::from_be_bytes(hex_to_array::<16>(fields[1], line_no));
                let fp = hex_to_array::<32>(fields[2], line_no);
                case.candidates.push((id, fp));
            }
            "h" => {
                assert_eq!(fields.len(), 3, "fixture line {line_no}: h needs 3 fields");
                let case = current
                    .as_mut()
                    .unwrap_or_else(|| panic!("fixture line {line_no}: h outside a case"));
                let id = u128::from_be_bytes(hex_to_array::<16>(fields[1], line_no));
                let distance = fields[2]
                    .parse::<u32>()
                    .unwrap_or_else(|e| panic!("fixture line {line_no}: distance: {e}"));
                case.expected.push((id, distance));
            }
            "end" => {
                let case = current
                    .take()
                    .unwrap_or_else(|| panic!("fixture line {line_no}: end without case"));
                cases.push(case);
            }
            other => panic!("fixture line {line_no}: unknown record {other:?}"),
        }
    }
    assert!(current.is_none(), "fixture ends inside a case block");
    cases
}

/// Fingerprint from its 32 wire bytes: block k is bytes [8k, 8k+8) as little-endian u64.
fn fingerprint_from_wire(bytes: &[u8; 32]) -> Fingerprint256 {
    let word = |k: usize| u64::from_le_bytes(bytes[8 * k..8 * k + 8].try_into().unwrap());
    Fingerprint256::new(word(0), word(1), word(2), word(3))
}

/// Runs HammingNN::topK for one case: anchor, candidates, k, and the blocks bitmask
/// (bit k selects block k). Returns (row_id, distance) pairs in result order.
fn computed_hits(case: &Case) -> Vec<(u128, u32)> {
    let anchor = fingerprint_from_wire(&case.anchor);
    let candidates: Vec<(u128, Fingerprint256)> = case
        .candidates
        .iter()
        .map(|(id, bytes)| (*id, fingerprint_from_wire(bytes)))
        .collect();
    hamming_nn::top_k(&anchor, candidates, case.k, case.blocks)
        .into_iter()
        .map(|hit| (hit.row_id, hit.distance))
        .collect()
}

#[test]
fn crc32_iso_hdlc_matches_standard_check_value() {
    // The standard CRC-32 check value for the ASCII string "123456789".
    assert_eq!(crc32_iso_hdlc(b"123456789"), 0xCBF4_3926);
}

#[test]
#[should_panic(expected = "HammingNN fixture missing or unreadable")]
fn missing_fixture_fails_loudly_instead_of_skipping() {
    let _ = load_fixture_text("/nonexistent/substrate-kernel/hamming_nn_vectors.txt");
}

#[test]
fn hamming_nn_fixture_hits_match_expected_for_every_case() {
    let cases = parse_fixture(&load_fixture_text(FIXTURE_PATH));
    assert_eq!(cases.len(), 32, "hamming_nn.json has 32 cases");
    for case in &cases {
        let got = computed_hits(case);
        assert_eq!(
            got, case.expected,
            "case {}: hamming_nn::top_k hits differ from the fixture's expected hits",
            case.id
        );
    }
}

#[test]
fn hamming_nn_fixture_serialized_crc_matches_stored_output_crc32() {
    let cases = parse_fixture(&load_fixture_text(FIXTURE_PATH));
    let mut serialized = Vec::new();
    for case in &cases {
        for (row_id, distance) in computed_hits(case) {
            serialized.extend_from_slice(&row_id.to_be_bytes());
            serialized.extend_from_slice(&distance.to_le_bytes());
        }
    }
    let crc = crc32_iso_hdlc(&serialized);
    // Numeric CRC-32/ISO-HDLC value of the serialization. The harness stores the
    // same four bytes little-endian, so the stored string is the hex of the
    // reversed bytes (rendered below).
    assert_eq!(crc, 0xF115_C6EA, "CRC-32/ISO-HDLC of the HammingNN serialization");
    let rendered = format!("0x{}", hex_lower(&crc.to_le_bytes()));
    assert_eq!(
        rendered, STORED_OUTPUT_CRC32,
        "HammingNN serialization CRC: standard CRC-32/ISO-HDLC is 0x{crc:08x}; \
         harness rendering (LE bytes) is {rendered}; stored output_crc32 is {STORED_OUTPUT_CRC32}"
    );
}
