//! convert — one-shot plaintext-to-encrypted conversion, for cross-port
//! conformance runs.
//!
//! Usage: convert <source.sqlite> <dest.sqlite> <key-hex>
//!
//! The key is exactly 64 ASCII hex digits, either case: 32 raw bytes
//! (ESTATEENCRYPTION_SPEC E-2). A malformed key is refused before the source is
//! opened or the destination is created, with a fixed message that does not
//! repeat the argument.
//!
//! Runs the clone step the product runs (`export_encrypted_copy`), then prints
//! the destination's verification counts. It does not run the verify gate, the
//! swap, or daemon handling, so its output compares the clone across ports for
//! the same input.
//!
//! Exit status: 0 on success; 1 when the export fails, or when the count after a
//! successful export fails (the error's text goes to stderr); 2 on a usage error
//! or a malformed key-hex. When the count fails, the copy the export wrote is
//! removed before the exit, with its `-wal`, `-shm` and `-journal` siblings; an
//! export failure removes nothing here. The key is never echoed on stdout or
//! stderr.

// Cargo auto-discovers only top-level example files, so the shared decoder is
// pulled in by path (common/key_hex.rs, also used by digest).
#[path = "common/key_hex.rs"]
mod key_hex;

use std::ffi::OsString;
use std::path::Path;

/// The fixed stderr line for a key argument that is not a key. It never repeats
/// the argument, so a malformed key cannot reach stderr.
const KEY_HEX_MESSAGE: &str = "convert: key-hex must be 64 hex digits (0-9, a-f, A-F)";

fn main() {
    // args_os, not args: `std::env::args` panics on a non-UTF-8 argument, and its
    // panic text quotes the argument, which would echo a malformed key.
    let args: Vec<OsString> = std::env::args_os().collect();
    if args.len() != 4 {
        eprintln!("usage: convert <source> <dest> <key-hex>");
        std::process::exit(2);
    }
    // A non-UTF-8 argument is not hex, so it fails the same check as any other
    // malformed key. The key is checked before any file is touched.
    let Some(key) = args[3].to_str().and_then(key_hex::parse_key_hex) else {
        eprintln!("{KEY_HEX_MESSAGE}");
        std::process::exit(2);
    };

    let source = Path::new(&args[1]);
    let dest = Path::new(&args[2]);
    // The count runs only after a successful export. A failed count removes the
    // destination, because the export just created it and nothing will verify it.
    // An export failure skips the closure, so nothing here removes anything.
    let counts = estate_encryption::export_encrypted_copy(source, dest, &key).and_then(|()| {
        estate_encryption::verification_counts(dest, Some(&key)).inspect_err(|_| {
            estate_encryption::remove_database(dest);
        })
    });
    match counts {
        Ok(counts) => println!("{counts}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
