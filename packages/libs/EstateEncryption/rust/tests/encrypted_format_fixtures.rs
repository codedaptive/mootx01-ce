// codechi:test zut
//! The cross-port file-format gate (encrypted-format-gate, Part B; SPEC § 10.2).
//!
//! The pairs under `conformance/fixtures/encrypted-format/` are read here from temp copies,
//! for both producers (`swift`, `rust`) and both kinds (`estate`, `export`). The Rust suite
//! therefore opens, verifies and reads the Swift port's files as well as its own. A fixture
//! that is missing or too large FAILS its case; no case skips.
//!
//! Test paths are `<check module>::<producer>_<kind>`, for example
//! `g1_header::swift_estate`: eight checks by four cases, 32 tests. Run the gate alone with
//! `make test-one DIR=packages/libs/EstateEncryption/rust CARGO_TEST_ARGS="--test main encrypted_format_fixtures::"`.
//!
//! `write_fixtures` regenerates the `rust/` pair. It runs only when
//! `ESTATE_ENCRYPTION_WRITE_FIXTURES=1`, and is run alone with the filter in the fixtures README.
//!
//! The checks G1 to G8 are in `checks`; the fixtures, cases and helpers they share with
//! `write_fixtures` are in `support`.

mod checks;
mod support;

use std::path::Path;

use checks::*;
use estate_encryption::{
    export_encrypted_copy, migrate, open_raw, retain_original, DaemonControl, TrashItem,
};
use support::*;

/// Expands the four cases of one check into four `#[test]` functions in the enclosing module.
macro_rules! gate_cases {
    ($check:ident) => {
        #[test]
        fn swift_estate() {
            $check(Case { producer: "swift", kind: "estate" });
        }

        #[test]
        fn swift_export() {
            $check(Case { producer: "swift", kind: "export" });
        }

        #[test]
        fn rust_estate() {
            $check(Case { producer: "rust", kind: "estate" });
        }

        #[test]
        fn rust_export() {
            $check(Case { producer: "rust", kind: "export" });
        }
    };
}

mod g1_header {
    use super::*;
    gate_cases!(check_header);
}

mod g2_integrity {
    use super::*;
    gate_cases!(check_integrity);
}

mod g3_verify_counts {
    use super::*;
    gate_cases!(check_verify_counts);
}

mod g4_table_and_schema_parity {
    use super::*;
    gate_cases!(check_table_and_schema_parity);
}

mod g5_content {
    use super::*;
    gate_cases!(check_content);
}

mod g6_wrong_key {
    use super::*;
    gate_cases!(check_wrong_key);
}

mod g7_tamper {
    use super::*;
    #[test]
    fn all_fixtures() {
        check_tamper(&[
            Case { producer: "swift", kind: "estate" },
            Case { producer: "swift", kind: "export" },
            Case { producer: "rust", kind: "estate" },
            Case { producer: "rust", kind: "export" },
        ]);
    }
}

mod g8_fixture_present {
    use super::*;
    gate_cases!(check_fixture_present);
}

/// Regenerates the `rust/` pair. It runs only when `ESTATE_ENCRYPTION_WRITE_FIXTURES=1`. Otherwise
/// it returns at once and says so on stderr: `io::stderr` is not captured by the libtest harness,
/// so the line shows in the run's output.
///
/// Nothing is written unless the plaintext source renders to `expected-content.txt`, and nothing
/// is copied until both produced files render to it with the key.
#[test]
fn write_fixtures() {
    match std::env::var(WRITE_ENV) {
        Ok(value) if value == "1" => {}
        _ => {
            crate::common::announce_skip(
                "write_fixtures",
                &format!("set {WRITE_ENV}=1 to regenerate the rust/ pair"),
            );
            return;
        }
    }

    let key = read_key();
    let expected = expected_content();
    let scratch = Scratch::new("write-fixtures");

    let source = build_source(scratch.path(), "source.sqlite");
    let source_conn = open_raw(&source, None).expect("open the plaintext source");
    assert_eq!(
        render_content(&source_conn),
        expected,
        "the plaintext source does not render to expected-content.txt; nothing was written"
    );
    drop(source_conn);

    // The export is an encrypted copy of the built source.
    let export = scratch.path().join("export.sqlite");
    export_encrypted_copy(&source, &export, &key).expect("export the source");

    // The estate is a second, independent build of the source, migrated in place. The daemon is
    // not running, and the original is kept beside the estate, never sent to the system Trash.
    let estate = build_source(scratch.path(), "estate.sqlite");
    let trash: TrashItem = Box::new(retain_original);
    migrate(&estate, &key, &DaemonControl::none(), &trash).expect("migrate the estate");

    for produced in [&estate, &export] {
        for suffix in SIDECARS {
            assert!(
                !sidecar(produced, suffix).exists(),
                "{} has a {suffix} sidecar; the copy would be incomplete",
                produced.display()
            );
        }
    }

    let port_dir = Path::new(FIXTURE_DIR).join("rust");
    std::fs::create_dir_all(&port_dir).expect("create the rust/ fixture directory");
    for (produced, name) in [(&estate, "estate.sqlite"), (&export, "export.sqlite")] {
        let conn = open_raw(produced, Some(&key[..])).expect("open the produced file with the key");
        assert_eq!(
            render_content(&conn),
            expected,
            "{name} does not render to expected-content.txt; nothing was copied"
        );
        drop(conn);
    }
    for (produced, name) in [(&estate, "estate.sqlite"), (&export, "export.sqlite")] {
        std::fs::copy(produced, port_dir.join(name)).expect("copy the produced file into rust/");
    }
}
