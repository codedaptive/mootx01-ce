// codechi:test zut
//! Model-free acceptance configuration and package-member safety checks.

mod adversarial;
mod support;

use crate::scratch::ScratchDir;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use support::{compare_skip_line, AcceptanceEnvironment};

/// The install cases corrupt only a regular file inside the unpacked copy: a
/// link member (here to a file outside the copy), an absolute path and a
/// climbing path are refused. Model-free; this symlink test runs on Unix lanes.
#[cfg(unix)]
#[test]
fn an_install_cases_member_path_cannot_lead_out_of_the_unpacked_package() {
    let root = ScratchDir::new("kgf-member");
    let unpacked = root.join("unpacked");
    std::fs::create_dir_all(unpacked.join("member")).unwrap();
    std::fs::write(root.join("outside.bin"), b"x").unwrap();
    std::fs::write(unpacked.join("member/model.bin"), b"x").unwrap();
    std::os::unix::fs::symlink(root.join("outside.bin"), unpacked.join("member/link.bin")).unwrap();
    assert!(adversarial::package_member("member/model.bin", &unpacked).is_some());
    for member in ["member/link.bin", "/etc/hosts", "../outside.bin", "member"] {
        assert!(adversarial::package_member(member, &unpacked).is_none(), "{member}");
    }
}

/// Writes a regular file at `path`, making its folders.
fn write_script(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "# compare fixture\n").unwrap();
}

/// The compare script `AcceptanceEnvironment::read` selects for `bundle` with
/// `variables` added to the gate's two variables. Only the given map is read.
fn selected_compare_script(bundle: &Path, variables: &[(&str, String)]) -> Option<PathBuf> {
    let mut environment = BTreeMap::from([
        ("KGF_ACCEPTANCE_BUNDLE".to_string(), bundle.display().to_string()),
        ("KGF_ACCEPTANCE_MANIFEST".to_string(), "models.json".to_string()),
    ]);
    environment.extend(variables.iter().map(|(name, value)| (name.to_string(), value.clone())));
    AcceptanceEnvironment::read(&environment).compare_script
}

/// `KGF_MODEL_LAB` names the lab: its compare script is
/// `<lab>/extractor/acceptance_compare.py`, wherever the bundle sits.
#[test]
fn compare_script_uses_configured_lab_root() {
    let root = ScratchDir::new("kgf-compare-script");
    let script = root.join("lab/extractor/acceptance_compare.py");
    write_script(&script);
    let lab = [("KGF_MODEL_LAB", root.join("lab").display().to_string())];
    for bundle in [root.join("runs/extractor/acceptance/bundle-a"), root.join("elsewhere/bundle-b")] {
        assert_eq!(selected_compare_script(&bundle, &lab), Some(script.clone()), "bundle {}", bundle.display());
    }
}

/// An explicit `KGF_ACCEPTANCE_COMPARE` wins over the lab, whether the lab is
/// unset, empty or configured.
#[test]
fn compare_script_explicit_override_wins() {
    let root = ScratchDir::new("kgf-compare-script");
    let lab_root = root.join("lab");
    write_script(&lab_root.join("extractor/acceptance_compare.py"));
    let explicit = root.join("explicit/compare.py");
    write_script(&explicit);
    let bundle = root.join("runs/extractor/acceptance/bundle");
    for lab in [None, Some(String::new()), Some(lab_root.display().to_string())] {
        let mut variables = vec![("KGF_ACCEPTANCE_COMPARE", explicit.display().to_string())];
        variables.extend(lab.map(|value| ("KGF_MODEL_LAB", value)));
        assert_eq!(selected_compare_script(&bundle, &variables), Some(explicit.clone()), "variables {variables:?}");
    }
}

/// An empty `KGF_ACCEPTANCE_COMPARE` is no override: the configured lab's script is used.
#[test]
fn compare_script_empty_override_falls_back_to_lab() {
    let root = ScratchDir::new("kgf-compare-script");
    let script = root.join("lab/extractor/acceptance_compare.py");
    write_script(&script);
    let variables = [("KGF_ACCEPTANCE_COMPARE", String::new()), ("KGF_MODEL_LAB", root.join("lab").display().to_string())];
    assert_eq!(selected_compare_script(&root.join("runs/extractor/acceptance/bundle"), &variables), Some(script));
}

/// With neither variable set nothing is selected, even with a script at
/// `extractor/acceptance_compare.py` inside the bundle directory.
#[test]
fn compare_script_unset_lab_skips_comparison() {
    let root = ScratchDir::new("kgf-compare-script");
    let bundle = root.join("runs/extractor/acceptance/bundle");
    write_script(&bundle.join("extractor/acceptance_compare.py"));
    assert_eq!(selected_compare_script(&bundle, &[]), None);
}

/// An empty `KGF_MODEL_LAB` selects nothing, alone or with an empty override.
#[test]
fn compare_script_empty_lab_skips_comparison() {
    let root = ScratchDir::new("kgf-compare-script");
    let bundle = root.join("runs/extractor/acceptance/bundle");
    assert_eq!(selected_compare_script(&bundle, &[("KGF_MODEL_LAB", String::new())]), None);
    let both_empty = [("KGF_ACCEPTANCE_COMPARE", String::new()), ("KGF_MODEL_LAB", String::new())];
    assert_eq!(selected_compare_script(&bundle, &both_empty), None);
}

/// A missing explicit override selects nothing; it does not fall back to the lab.
#[test]
fn compare_script_missing_override_does_not_fall_back() {
    let root = ScratchDir::new("kgf-compare-script");
    write_script(&root.join("lab/extractor/acceptance_compare.py"));
    let variables = [("KGF_ACCEPTANCE_COMPARE", root.join("missing/compare.py").display().to_string()),
        ("KGF_MODEL_LAB", root.join("lab").display().to_string())];
    assert_eq!(selected_compare_script(&root.join("runs/extractor/acceptance/bundle"), &variables), None);
}

/// A directory given as the override is not a script, and it does not fall back to the lab.
#[test]
fn compare_script_directory_override_does_not_fall_back() {
    let root = ScratchDir::new("kgf-compare-script");
    write_script(&root.join("lab/extractor/acceptance_compare.py"));
    let directory = root.join("override-dir");
    std::fs::create_dir_all(&directory).unwrap();
    let variables = [("KGF_ACCEPTANCE_COMPARE", directory.display().to_string()),
        ("KGF_MODEL_LAB", root.join("lab").display().to_string())];
    assert_eq!(selected_compare_script(&root.join("runs/extractor/acceptance/bundle"), &variables), None);
}

/// A missing compare script yields one skip line naming the path; a present
/// one yields none.
#[test]
fn compare_script_missing_file_is_reported() {
    let missing = Path::new("/lab-fixture/extractor/acceptance_compare.py");
    assert_eq!(compare_skip_line(missing).as_deref(), Some(
        "kgf_acceptance: acceptance_compare.py skipped: no file at /lab-fixture/extractor/acceptance_compare.py \
         (set KGF_ACCEPTANCE_COMPARE)"));
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(compare_skip_line(&manifest.join("Cargo.toml")), None);
    assert!(compare_skip_line(manifest).is_some());
}
