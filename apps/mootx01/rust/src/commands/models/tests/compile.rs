// codechi:test rit
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::rc::Rc;

use model_runtime_kit::ModelComputeUnit;

use super::support::{entry, exited, temp};
use crate::commands::models::{compiled_with_gpu_rerun, installer, CompilePackage, CompileReport, InstallOutcome, ManifestEntry};

#[test]
fn a_mootai_death_fails_every_unit_it_did_not_report() {
    let check = |name: &str, directory: &str, stdout: &str, exit: Result<ExitStatus, String>, expected: &[&str]| {
        let report = CompileReport::new(Path::new(directory), stdout, exit, &ModelComputeUnit::ALL);
        assert_eq!(report.lines, expected, "{name}");
    };
    let rows: [(&str, &str, &str, Result<ExitStatus, String>, &[&str]); 4] = [
        ("clean exit", "/m/models/judge-x", "compiling judge-x on neural-engine\njudge-x on neural-engine: compiled\njudge-x on gpu: already compiled\n\
judge-x on cpu: nothing to compile\n", Ok(exited(0)), &[
            "judge-x on neural-engine: compiled", "judge-x on gpu: already compiled", "judge-x on cpu: nothing to compile"]),
        ("exit 1 after one line", "/m/models/judge-x", "compiling judge-x on neural-engine\njudge-x on neural-engine: compiled\ncompiling judge-x on gpu\n",
            Ok(exited(1)), &["judge-x on neural-engine: compiled",
            "judge-x on gpu: failed, mootai exited (1)", "judge-x on cpu: failed, mootai exited (1)"]),
        ("spawn error", "/m/models/judge-x", "", Err("No such file or directory (os error 2)".to_string()), &[
            "judge-x on neural-engine: failed, mootai exited (No such file or directory (os error 2))",
            "judge-x on gpu: failed, mootai exited (No such file or directory (os error 2))",
            "judge-x on cpu: failed, mootai exited (No such file or directory (os error 2))"]),
        ("exit 1 with a second model open", "/m/models/kgf-finders", "compiling A on neural-engine\nA on neural-engine: compiled\n\
compiling A on gpu\nA on gpu: compiled\ncompiling B on neural-engine\nB on neural-engine: compiled\ncompiling B on gpu\n",
            Ok(exited(1)), &["A on neural-engine: compiled", "A on gpu: compiled", "B on neural-engine: compiled",
            "B on gpu: failed, mootai exited (1)", "kgf-finders on neural-engine: failed, mootai exited (1)",
            "kgf-finders on gpu: failed, mootai exited (1)", "kgf-finders on cpu: failed, mootai exited (1)"]),
    ];
    for (name, directory, stdout, exit, expected) in rows { check(name, directory, stdout, exit, expected); }
    #[cfg(unix)]
    check("signal", "/m/models/judge-x", "compiling judge-x on neural-engine\n", Ok(std::os::unix::process::ExitStatusExt::from_raw(9)), &[
        "judge-x on neural-engine: failed, mootai exited (signal 9)", "judge-x on gpu: failed, mootai exited (signal 9)",
        "judge-x on cpu: failed, mootai exited (signal 9)"]);
    let report = CompileReport { lines: vec!["x on gpu: compiled".into(), "x on cpu: failed, boom".into()] };
    assert_eq!(report.suffix(), "; compile: x on gpu: compiled, x on cpu: failed, boom");
    assert_eq!(CompileReport { lines: Vec::new() }.suffix(), "");
}

#[test]
fn a_compile_report_extends_the_line_and_never_refuses() {
    let dir = temp("compile-line-after");
    let settings = dir.canonical.join("settings");
    std::fs::create_dir_all(&settings).unwrap();
    let configured = std::env::temp_dir().join("configured");
    std::fs::write(settings.join("config.json"),
        serde_json::json!({"fact_extraction": {"selector_package": configured}}).to_string()).unwrap();
    let models = settings.join("models");
    let installed = |id: &str| InstallOutcome::Installed { id: id.into(), directory: PathBuf::from("/m/x"), weights_id: "w".into() };
    let rows: Vec<(&str, InstallOutcome, ManifestEntry, Option<&Path>, &str, Vec<(PathBuf, Option<PathBuf>, Vec<ModelComputeUnit>)>)> = vec![
        ("installed finder", installed("finder-x"), entry("finder-x", "finder"), None,
            "✓ finder-x: installed at /m/x (weights w); compile: x on cpu: failed, boom", vec![(models.join("finder-x"), None, ModelComputeUnit::ALL.to_vec())]),
        ("unchanged judge, explicit selector", InstallOutcome::Unchanged { id: "judge-x".into() }, entry("judge-x", "judge"),
            Some(Path::new("/explicit")), "✓ judge-x: already installed from the same tarball; compile: x on cpu: failed, boom",
            vec![(models.join("judge-x"), Some(PathBuf::from("/explicit")), ModelComputeUnit::ALL.to_vec())]),
        ("unchanged judge, configured selector", InstallOutcome::Unchanged { id: "judge-x".into() }, entry("judge-x", "judge"),
            None, "✓ judge-x: already installed from the same tarball; compile: x on cpu: failed, boom",
            vec![(models.join("judge-x"), Some(configured.clone()), ModelComputeUnit::ALL.to_vec())]),
        ("installed extractor", installed("tiny"), entry("tiny", "extractor"), None,
            "✓ tiny: installed at /m/x (weights w); compile: x on cpu: failed, boom", vec![(models.join("tiny"), None, ModelComputeUnit::ALL.to_vec())]),
        ("refused finder", InstallOutcome::Refused { id: "finder-x".into(), reason: "bad".into() }, entry("finder-x", "finder"),
            None, "✗ finder-x: refused, bad", vec![]),
    ];
    for (name, outcome, entry, selector, expected, expected_calls) in rows {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut installer = installer(&settings);
        let seen = Rc::clone(&calls);
        installer.compile = Some(Box::new(move |directory: &Path, selector: Option<&Path>, units: &[ModelComputeUnit]| {
            seen.borrow_mut().push((directory.to_path_buf(), selector.map(Path::to_path_buf), units.to_vec()));
            CompileReport { lines: vec!["x on cpu: failed, boom".into()] }
        }));
        assert_eq!(installer.line_after(&outcome, &entry, selector), expected, "{name}");
        assert_eq!(*calls.borrow(), expected_calls, "{name}");
    }
}

#[test]
fn a_gpu_barred_by_an_engine_refusal_compiles_once_more_on_the_gpu_alone() {
    let dir = temp("compile-barred-gpu");
    let settings = dir.canonical.join("settings");
    std::fs::create_dir_all(&settings).unwrap();
    let models = settings.join("models");
    let report = |lines: &[&str]| CompileReport { lines: lines.iter().map(|line| line.to_string()).collect() };
    let all = ModelComputeUnit::ALL.to_vec();
    let gpu = vec![ModelComputeUnit::Gpu];
    let barred_a = report(&["A on neural-engine: compiled", "A on gpu: barred by an engine refusal", "A on cpu: compiled"]);
    let rows: Vec<(&str, ManifestEntry, Option<&Path>, Vec<CompileReport>, &str, Vec<(PathBuf, Option<PathBuf>, Vec<ModelComputeUnit>)>)> = vec![
        ("no barred line", entry("pkg", "finder"), None,
            vec![report(&["A on neural-engine: compiled", "A on gpu: compiled", "A on cpu: compiled"]), report(&["A on gpu: rerun"])],
            "✓ pkg: already installed from the same tarball; compile: A on neural-engine: compiled, A on gpu: compiled, A on cpu: compiled",
            vec![(models.join("pkg"), None, all.clone())]),
        ("barred gpu replaced", entry("pkg", "finder"), None, vec![barred_a.clone(), report(&["A on gpu: compiled"])],
            "✓ pkg: already installed from the same tarball; compile: A on neural-engine: compiled, A on gpu: compiled, A on cpu: compiled",
            vec![(models.join("pkg"), None, all.clone()), (models.join("pkg"), None, gpu.clone())]),
        ("only the barred model replaced", entry("pkg", "finder"), None,
            vec![report(&["A on neural-engine: compiled", "A on gpu: compiled", "B on neural-engine: compiled", "B on gpu: barred by an engine refusal"]),
                report(&["A on gpu: already compiled", "B on gpu: compiled"])],
            "✓ pkg: already installed from the same tarball; compile: A on neural-engine: compiled, A on gpu: compiled, \
B on neural-engine: compiled, B on gpu: compiled",
            vec![(models.join("pkg"), None, all.clone()), (models.join("pkg"), None, gpu.clone())]),
        ("rerun death fails only the gpu", entry("pkg", "finder"), None,
            vec![barred_a.clone(), CompileReport::new(&models.join("pkg"), "compiling A on gpu\n", Ok(exited(1)), &[ModelComputeUnit::Gpu])],
            "✓ pkg: already installed from the same tarball; compile: A on neural-engine: compiled, A on gpu: failed, mootai exited (1), \
A on cpu: compiled, pkg on gpu: failed, mootai exited (1)",
            vec![(models.join("pkg"), None, all.clone()), (models.join("pkg"), None, gpu.clone())]),
        ("both runs die, the barred line and the gpu failure stay", entry("pkg", "finder"), None,
            vec![CompileReport::new(&models.join("pkg"), "compiling A on neural-engine\nA on neural-engine: compiled\ncompiling A on gpu\n\
A on gpu: barred by an engine refusal\n", Ok(exited(1)), &ModelComputeUnit::ALL),
                CompileReport::new(&models.join("pkg"), "", Ok(exited(1)), &[ModelComputeUnit::Gpu])],
            "✓ pkg: already installed from the same tarball; compile: A on neural-engine: compiled, A on gpu: barred by an engine refusal, \
pkg on cpu: failed, mootai exited (1), pkg on gpu: failed, mootai exited (1)",
            vec![(models.join("pkg"), None, all.clone()), (models.join("pkg"), None, gpu.clone())]),
        ("barred again, no second rerun",entry("pkg", "finder"), None,
            vec![barred_a.clone(), report(&["A on gpu: barred by an engine refusal"]), report(&["A on gpu: compiled"])],
            "✓ pkg: already installed from the same tarball; compile: A on neural-engine: compiled, A on gpu: barred by an engine refusal, \
A on cpu: compiled",
            vec![(models.join("pkg"), None, all.clone()), (models.join("pkg"), None, gpu.clone())]),
        ("judge keeps its selector", entry("judge-x", "judge"), Some(Path::new("/explicit")),
            vec![report(&["judge-x on gpu: barred by an engine refusal"]), report(&["judge-x on gpu: compiled"])],
            "✓ judge-x: already installed from the same tarball; compile: judge-x on gpu: compiled",
            vec![(models.join("judge-x"), Some(PathBuf::from("/explicit")), all.clone()),
                (models.join("judge-x"), Some(PathBuf::from("/explicit")), gpu.clone())]),
    ];
    for (name, entry, selector, script, expected, expected_calls) in rows {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut installer = installer(&settings);
        let seen = Rc::clone(&calls);
        installer.compile = Some(Box::new(move |directory: &Path, selector: Option<&Path>, units: &[ModelComputeUnit]| {
            let mut seen = seen.borrow_mut();
            seen.push((directory.to_path_buf(), selector.map(Path::to_path_buf), units.to_vec()));
            script[seen.len() - 1].clone()
        }));
        let outcome = InstallOutcome::Unchanged { id: entry.id.clone() };
        assert_eq!(installer.line_after(&outcome, &entry, selector), expected, "{name}");
        assert_eq!(*calls.borrow(), expected_calls, "{name}");
    }
}

#[test]
fn compiled_with_gpu_rerun_reruns_a_barred_gpu_once() {
    let report = |lines: &[&str]| CompileReport { lines: lines.iter().map(|line| line.to_string()).collect() };
    let directory = PathBuf::from("/m/models/arctic-embed-s-w60");
    let all = ModelComputeUnit::ALL.to_vec();
    let gpu = vec![ModelComputeUnit::Gpu];
    let rows: Vec<(&str, Vec<CompileReport>, Vec<&str>, Vec<Vec<ModelComputeUnit>>)> = vec![
        ("no barred line", vec![report(&["E on gpu: compiled", "E on cpu: compiled"]), report(&["E on gpu: rerun"])],
            vec!["E on gpu: compiled", "E on cpu: compiled"], vec![all.clone()]),
        ("barred gpu rerun once", vec![report(&["E on gpu: barred by an engine refusal", "E on cpu: compiled"]),
            report(&["E on gpu: compiled"]), report(&["E on gpu: third"])],
            vec!["E on gpu: compiled", "E on cpu: compiled"], vec![all.clone(), gpu.clone()]),
        ("barred again, no second rerun", vec![report(&["E on gpu: barred by an engine refusal"]),
            report(&["E on gpu: barred by an engine refusal"]), report(&["E on gpu: third"])],
            vec!["E on gpu: barred by an engine refusal"], vec![all.clone(), gpu.clone()]),
    ];
    for (name, script, expected, expected_units) in rows {
        let calls = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&calls);
        let compile: CompilePackage = Box::new(move |directory: &Path, selector: Option<&Path>, units: &[ModelComputeUnit]| {
            let mut seen = seen.borrow_mut();
            seen.push((directory.to_path_buf(), selector.map(Path::to_path_buf), units.to_vec()));
            script[seen.len() - 1].clone()
        });
        assert_eq!(compiled_with_gpu_rerun(&compile, &directory, None, &ModelComputeUnit::ALL).lines, expected, "{name}");
        let expected_calls: Vec<_> = expected_units.into_iter().map(|units| (directory.clone(), None, units)).collect();
        assert_eq!(*calls.borrow(), expected_calls, "{name}");
    }
}
