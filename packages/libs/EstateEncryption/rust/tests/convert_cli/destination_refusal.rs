// codechi:test zut
//! V13 and gates 3 and 6: a destination the export refuses exits 1 with the refusal
//! line and leaves the source and the existing file as they were.

use std::path::{Path, PathBuf};
use std::process::Command;

use estate_encryption::{detect_estate_file_state, EstateFileState};

use super::support::{
    convert_binary, expect_no_breaches, export_refusal_breaches, plaintext_source, run_convert,
    Scratch, SAME_FILE_LINE,
};

/// The stderr line for a destination with anything already at its path.
const EXISTS_LINE: &str = "estate encryption attach failed: the destination already exists\n";

/// V13, destination is the source. `convert S S <valid key>` exits 1 with the
/// same-file refusal and prints nothing on stdout. The source keeps its bytes and
/// still classifies as plaintext. The key is valid, so the exit status is the
/// export's, not the key refusal's.
#[test]
fn a_destination_that_is_the_source_exits_1_and_leaves_the_source_plaintext() {
    let scratch = Scratch::new("destination-is-source");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let before = std::fs::read(&source).expect("read the source fixture");
    let key_hex = "ab".repeat(32);

    let out = run_convert(&source, &source, &key_hex);

    let mut breaches = export_refusal_breaches("same file", &out, SAME_FILE_LINE, &key_hex);
    match std::fs::read(&source) {
        Ok(bytes) if bytes == before => {}
        Ok(_) => breaches.push("source bytes changed".to_string()),
        Err(e) => breaches.push(format!("source unreadable after the run: {e}")),
    }
    if detect_estate_file_state(&source) != EstateFileState::Plaintext {
        breaches.push("source no longer classifies as plaintext".to_string());
    }
    expect_no_breaches(breaches);
}

/// V13, destination is an existing text file. `convert S D <valid key>` with `D` a
/// text file exits 1 with the already-exists refusal, prints nothing on stdout, and
/// leaves `D` byte-identical. The file is not the export's to remove.
#[test]
fn an_existing_text_file_destination_exits_1_and_is_left_intact() {
    let scratch = Scratch::new("destination-text-file");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let dest = scratch.path().join("notes.sqlite");
    let note: &[u8] = b"these are notes, not an estate\n";
    std::fs::write(&dest, note).expect("write the text-file fixture");
    let key_hex = "ab".repeat(32);

    let out = run_convert(&source, &dest, &key_hex);

    let mut breaches = export_refusal_breaches("existing text file", &out, EXISTS_LINE, &key_hex);
    match std::fs::read(&dest) {
        Ok(bytes) if bytes == note => {}
        Ok(_) => breaches.push("destination bytes changed".to_string()),
        Err(e) => breaches.push(format!("destination unreadable after the run: {e}")),
    }
    expect_no_breaches(breaches);
}

/// Gate 6, destination is the source's `-wal`. `convert S S-wal <valid key>` exits 1
/// with the same-file refusal and prints nothing on stdout. The source keeps its
/// bytes and still classifies as plaintext, and no file is created at the sibling
/// path.
#[test]
fn a_wal_destination_naming_the_source_exits_1_and_leaves_the_source_plaintext() {
    let scratch = Scratch::new("destination-is-source-wal");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let before = std::fs::read(&source).expect("read the source fixture");
    let dest = PathBuf::from(format!("{}-wal", source.display()));
    let key_hex = "ab".repeat(32);

    let out = run_convert(&source, &dest, &key_hex);

    let mut breaches = export_refusal_breaches("source's -wal", &out, SAME_FILE_LINE, &key_hex);
    match std::fs::read(&source) {
        Ok(bytes) if bytes == before => {}
        Ok(_) => breaches.push("source bytes changed".to_string()),
        Err(e) => breaches.push(format!("source unreadable after the run: {e}")),
    }
    if detect_estate_file_state(&source) != EstateFileState::Plaintext {
        breaches.push("source no longer classifies as plaintext".to_string());
    }
    if std::fs::symlink_metadata(&dest).is_ok() {
        breaches.push("a file was created at the source's -wal path".to_string());
    }
    expect_no_breaches(breaches);
}

/// Gate 3, working-directory-relative spelling. The child runs with the scratch
/// directory as its working directory and receives `./<name>` as both the source and
/// the destination, so the destination names the source by a relative spelling. The
/// source keeps its bytes and still classifies as plaintext.
#[test]
fn a_relative_spelling_of_the_source_exits_1_and_leaves_the_source_plaintext() {
    let scratch = Scratch::new("relative-spelling");
    let source = plaintext_source(scratch.path(), [3, 1, 4, 1]);
    let name = source.file_name().expect("the source has a file name").to_os_string();
    let relative = Path::new(".").join(&name);
    let before = std::fs::read(&source).expect("read the source fixture");
    let key_hex = "ab".repeat(32);

    let out = Command::new(convert_binary())
        .current_dir(scratch.path())
        .arg(&relative)
        .arg(&relative)
        .arg(&key_hex)
        .output()
        .expect("spawn the convert example");

    let mut breaches = export_refusal_breaches("relative spelling", &out, SAME_FILE_LINE, &key_hex);
    match std::fs::read(&source) {
        Ok(bytes) if bytes == before => {}
        Ok(_) => breaches.push("source bytes changed".to_string()),
        Err(e) => breaches.push(format!("source unreadable after the run: {e}")),
    }
    if detect_estate_file_state(&source) != EstateFileState::Plaintext {
        breaches.push("source no longer classifies as plaintext".to_string());
    }
    expect_no_breaches(breaches);
}
