//! commands/serve/tests/support.rs — shared helpers for serve's tests: the mount-set builder, the
//! recorded-mounts notice probe, the skipped-mount recovery probe and serve's whole production text.

use std::path::Path;

use super::MountRecovery;
use crate::commands::serve::applied_recorded_names::applied_recorded_names;
use crate::commands::serve::mount_set_inputs::MountSetInputs;
use crate::commands::serve::recorded_mounts_not_applied::recorded_mounts_not_applied;
use crate::commands::serve::serve_mount_names::serve_mount_names;

/// Builds the mount set for one contract vector. `mounted` is the install
/// catalog's `mounted()` list, so its first name is the active estate.
pub(super) fn mount_set(
    mounted: &[&str],
    served: &str,
    serve_is_active: bool,
    http: bool,
    frozen: bool,
    in_memory: bool,
    argv: &[&str],
) -> Vec<String> {
    let mounted: Vec<String> = mounted.iter().map(|name| name.to_string()).collect();
    let argv: Vec<String> = argv.iter().map(|name| name.to_string()).collect();
    let active = mounted.first().map(String::as_str).unwrap_or("");
    serve_mount_names(&MountSetInputs {
        active,
        mounted: &mounted,
        served,
        serve_is_active,
        http,
        frozen,
        in_memory,
        argv: &argv,
    })
}

/// Whether the recorded-mounts notice is due for a serve with no `--mount`
/// arguments; `mounted` is the catalog's list, active estate first.
pub(super) fn due(mounted: &[&str], served: &str, serve_is_active: bool, http: bool, frozen: bool, in_memory: bool) -> bool {
    let mounted: Vec<String> = mounted.iter().map(|name| name.to_string()).collect();
    let active = mounted.first().map(String::as_str).unwrap_or("");
    recorded_mounts_not_applied(&MountSetInputs {
        active,
        mounted: &mounted,
        served,
        serve_is_active,
        http,
        frozen,
        in_memory,
        argv: &[],
    })
}

/// The recovery a skipped mount's hint names for an HTTP serve over the catalog
/// `["default", "lab"]`, counting as recorded only the names this serve applies.
pub(super) fn recovery(name: &str, serve_is_active: bool, in_memory: bool, argv: &[&str]) -> MountRecovery {
    let mounted: Vec<String> = ["default", "lab"].iter().map(|n| n.to_string()).collect();
    let argv: Vec<String> = argv.iter().map(|n| n.to_string()).collect();
    let inputs = MountSetInputs {
        active: "default",
        mounted: &mounted,
        served: if serve_is_active { "default" } else { "work" },
        serve_is_active,
        http: true,
        frozen: false,
        in_memory,
        argv: &argv,
    };
    let applied: Vec<String> = applied_recorded_names(&inputs).into_iter().map(str::to_owned).collect();
    super::mount_recovery(name, &applied, &argv)
}

/// serve's whole production text, for the source-shape guards that cover all of serve: serve.rs up
/// to its test module, then every `*.rs` file directly in src/commands/serve/ (not tests.rs and not
/// the tests/ folder), sorted by file name so the text is the same on every run.
pub(super) fn serve_production_text() -> String {
    let serve_rs = include_str!("../../serve.rs");
    let mut text = serve_rs[..serve_rs
        .find("#[cfg(test)]\nmod tests")
        .expect("tests module marker not found in serve.rs")]
        .to_owned();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands/serve");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("read src/commands/serve")
        .map(|entry| entry.expect("read a src/commands/serve entry").path())
        .filter(|path| {
            path.is_file()
                && path.extension().is_some_and(|ext| ext == "rs")
                && path.file_name().is_some_and(|name| name != "tests.rs")
        })
        .collect();
    files.sort();
    for file in files {
        text.push_str(&std::fs::read_to_string(&file).expect("read a serve production file"));
    }
    text
}
