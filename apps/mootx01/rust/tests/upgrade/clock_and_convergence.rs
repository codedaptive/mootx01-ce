// codechi:test rit
//! The command's one clock read, and the install routine that every converging
//! path of `upgrade` and `install` runs.

use std::fs;
use std::path::{Path, PathBuf};

/// The data clocks: each yields the wall-clock instant an estate step would stamp.
const CLOCKS: [&str; 4] = ["wall_now_millis()", "now_millis()", "SystemTime::now()", "Utc::now()"];

/// Every production file of the `upgrade` module as (path under `src/commands`,
/// source), sorted by path: `upgrade.rs` cut at its test-support module (what
/// follows is module declarations and re-exports, with no function bodies), plus every `.rs`
/// under `upgrade/` except the test files and folders.
fn upgrade_production_sources() -> Vec<(String, String)> {
    let commands = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands");
    let mut files = vec![commands.join("upgrade.rs")];
    collect_production_files(&commands.join("upgrade"), &mut files);
    files.sort();
    files.iter().map(|path| {
        let text = fs::read_to_string(path).expect("read upgrade source");
        let name = path.strip_prefix(&commands).expect("under src/commands").display().to_string();
        let production = match name.as_str() {
            "upgrade.rs" => text[..text.find("pub(crate) mod daemon_test_support").expect("test support module")].to_string(),
            _ => text,
        };
        (name, production)
    }).collect()
}

fn collect_production_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read upgrade folder") {
        let path = entry.expect("folder entry").path();
        let name = path.file_name().and_then(|name| name.to_str()).expect("utf-8 file name").to_string();
        if path.is_dir() {
            if name != "tests" && !name.ends_with("_tests") {
                collect_production_files(&path, files);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs")
            && name != "daemon_test_support.rs" {
            files.push(path);
        }
    }
}

#[test]
fn command_reads_now_once_and_every_estate_step_takes_it() {
    let sources = upgrade_production_sources();
    let src = &sources.iter().find(|(name, _)| name == "upgrade.rs").expect("upgrade.rs").1;
    let start = src.find("pub fn run(").unwrap();
    let end = start + src[start..].find("\nfn ").expect("next function");
    let run = &src[start..end];
    assert_eq!(run.matches("wall_now_millis()").count(), 1, "one command instant");
    assert_eq!(run.matches("now_millis()").count(), 1, "no second millisecond clock");
    assert!(!run.contains("SystemTime::now()") && !run.contains("Utc::now()"), "no other clock in the command");
    let schema_start = src.find("fn run_schema_upgrade(").unwrap();
    let signature = &src[schema_start..schema_start + src[schema_start..].find('{').unwrap()];
    assert!(signature.contains("now_ms: i64"), "schema step accepts the command instant");

    // No data-clock site outside `run` is exempt. A duration or deadline read that
    // matched a clock pattern would be listed here as (file, exact source line, reason).
    let allowed: &[(&str, &str, &str)] = &[];
    let mut unexpected = Vec::new();
    for (name, text) in &sources {
        let command = if name == "upgrade.rs" { start..end } else { 0..0 };
        let mut offset = 0;
        for (index, line) in text.split_inclusive('\n').enumerate() {
            let position = offset;
            offset += line.len();
            let code = line.trim();
            if command.contains(&position) || code.starts_with("//")
                || allowed.iter().any(|(file, allowed_line, _)| file == name && code == *allowed_line) {
                continue;
            }
            if CLOCKS.iter().any(|clock| line.contains(clock)) {
                unexpected.push(format!("{name}:{}: {code}", index + 1));
            }
        }
    }
    assert!(sources.len() > 1, "the scan reaches the files under upgrade/");
    assert!(unexpected.is_empty(), "clock reads outside command: {unexpected:#?}");
}

/// Every path of `mootx01 upgrade` that converges the machine runs the install
/// routine, and only through `run_convergence`: it delegates to the tested
/// `run_converging_route` seam, which calls `install_convergence::run(`. Its callers are the `--converge-only`
/// pass, the re-exec fallback and the up-to-date path. The estate-only
/// sequence (`--backfill-only`, a transient estate) runs neither, and nothing
/// in the production code restarts the services or rematerializes plugins on
/// its own.
#[test]
fn converging_paths_run_the_install_routine_and_only_through_it() {
    let src = include_str!("../../src/commands/upgrade.rs");
    let production = &src[..src.find("pub(crate) mod daemon_test_support").expect("test support module")];
    let body_start = production.find("fn run_convergence(").expect("run_convergence");
    let body_end = body_start + production[body_start..].find("\n}\n").expect("run_convergence ends");
    assert!(production[body_start..body_end].contains("run_converging_route("), "production uses the tested route seam");
    let seam_start = production.find("fn run_converging_route(").unwrap();
    let seam_end = seam_start + production[seam_start..].find("\n}\n").unwrap();
    assert!(production[seam_start..seam_end].contains("install_convergence::run("));
    assert_eq!(production.matches("run_convergence(").count(), 4,
        "the definition plus the converge-only, fallback and up-to-date callers");
    let estate_start = production.find("    if estate_only {").expect("estate-only branch");
    let estate_end = estate_start + production[estate_start..].find("// Local-build path").expect("estate-only branch ends");
    let estate = &production[estate_start..estate_end];
    assert!(!estate.contains("install_convergence") && !estate.contains("run_convergence("),
        "the estate-only sequence must not run the install routine");
    for call in ["restart_services(", "converge_plugin_packages(", "migrate_permission_tiers("] {
        assert!(!production.contains(call), "{call} must run only through the install routine");
    }
}

/// `mootx01 install` runs the install routine after its depth pass and before
/// the service registration, without the restart (the registration starts the
/// services).
#[test]
fn install_runs_the_install_routine_before_service_registration() {
    let src = include_str!("../../src/commands/install.rs");
    let depth = src.find("println!(\"Integration depth: {}\"").expect("depth pass");
    let routine = src.find("super::install_convergence::run(&options, &steps").expect("install runs the install routine");
    let daemon = src.find("service::daemon_unit(&binary_path").expect("daemon registration");
    assert!(depth < routine && routine < daemon, "the routine runs after the depth pass and before the registration");
    let options = &src[src[..routine].rfind("install_convergence::Options {").expect("options")..routine];
    assert!(options.contains("restart_agents: false"), "install's routine must not restart the services");
    assert!(options.contains("migrate_permissions: !no_permissions"));
    // Every host this install wired is skipped, at every depth (server included).
    assert!(options.contains("skip_plugin_hosts: wired_ids.iter()"), "the plugin step must skip every wired host");
}
