// codechi:test zut
//! The success path: a valid key in either case exports the source and prints the
//! destination's counts.

use std::path::Path;
use std::process::Output;

use estate_encryption::{
    detect_estate_file_state, verification_counts, EstateFileState, VerificationCounts,
};

use super::support::{decode_hex, plaintext_source, run_convert, text, Scratch};

/// Asserts the success contract for one run: exit 0, stdout is exactly the
/// Display line for `expected`, stderr is empty, and the destination is
/// ciphertext that opens with `key` and holds `expected`.
fn expect_success(out: &Output, dest: &Path, key: &[u8], expected: VerificationCounts) {
    assert_eq!(
        out.status.code(),
        Some(0),
        "exit status; stderr was {:?}",
        text(&out.stderr)
    );
    assert_eq!(text(&out.stderr), "", "stderr must be empty on success");
    assert_eq!(
        text(&out.stdout),
        format!("{expected}\n"),
        "stdout must be the VerificationCounts line"
    );
    assert_eq!(
        detect_estate_file_state(dest),
        EstateFileState::Ciphertext,
        "the destination must be ciphertext"
    );
    let counts = verification_counts(dest, Some(key))
        .expect("the destination opens with the key that was passed");
    assert_eq!(counts, expected, "the destination holds the source's counts");
}

/// The success path is unchanged. A valid 64-digit key exports the source, exits
/// 0 with the `VerificationCounts` Display line on stdout and nothing on stderr,
/// and leaves an encrypted destination that opens with the decoded key and holds
/// the source's counts. The counts differ per table, so a swapped or dropped
/// table cannot match by accident.
#[test]
fn a_valid_key_exports_and_prints_the_destination_counts() {
    let scratch = Scratch::new("success");
    let source = plaintext_source(scratch.path(), [7, 3, 5, 11]);
    let dest = scratch.path().join("dest.sqlite");
    let key_hex = "ab".repeat(32);
    let key = decode_hex(&key_hex);

    let out = run_convert(&source, &dest, &key_hex);

    assert_eq!(
        text(&out.stdout),
        "drawers=7 kg_facts=3 tunnels=5 recall_trace=11\n",
        "stdout must be the exact counts line"
    );
    expect_success(
        &out,
        &dest,
        &key,
        VerificationCounts {
            drawers: 7,
            kg_facts: 3,
            tunnels: 5,
            recall_traces: 11,
        },
    );
}

/// Either case is accepted. An upper-case and mixed-case key exports and prints
/// the counts that its lower-case form would. The key decodes to 16 bytes of
/// 0xAB then 16 bytes of 0xCD, so the destination opens only if both halves
/// decode correctly.
#[test]
fn accepts_upper_and_mixed_case_hex() {
    let scratch = Scratch::new("accepts-case");
    let source = plaintext_source(scratch.path(), [2, 4, 6, 8]);
    let dest = scratch.path().join("dest.sqlite");
    let key_hex = format!("{}{}", "AB".repeat(16), "cd".repeat(16));
    let key = decode_hex(&key_hex);

    let out = run_convert(&source, &dest, &key_hex);

    expect_success(
        &out,
        &dest,
        &key,
        VerificationCounts {
            drawers: 2,
            kg_facts: 4,
            tunnels: 6,
            recall_traces: 8,
        },
    );
}
