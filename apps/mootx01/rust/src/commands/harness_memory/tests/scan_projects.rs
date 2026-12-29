// codechi:test rit
use super::super::*;
use super::support::*;

#[test]
fn scan_projects_excludes_hidden_files() {
    let dir = tempfile::tempdir().unwrap();
    write_memory(dir.path(), "proj", &[(".hidden", "x"), ("a..b", "z"), ("visible.md", "y")]);
    write_memory(dir.path(), ".hidden-proj", &[("note.md", "n")]);
    write_memory(dir.path(), "only-hidden", &[(".x", "x")]);

    let result = scan_projects(dir.path());
    assert_eq!(result.keys().collect::<Vec<_>>(), ["proj"]);
    let names: Vec<_> = result["proj"].iter().map(|p| p.file_name().unwrap().to_str().unwrap()).collect();
    assert_eq!(names, ["visible.md"]);
}

#[cfg(target_os = "linux")]
#[test]
fn scan_projects_lists_non_utf8_project_dir() {
    use std::os::unix::ffi::OsStrExt;
    let dir = tempfile::tempdir().unwrap();
    let name = std::ffi::OsStr::from_bytes(b"proj-\xff");
    let memory = dir.path().join("projects").join(name).join("memory");
    fs::create_dir_all(&memory).unwrap();
    fs::write(memory.join("a.md"), "a").unwrap();

    let result = scan_projects(dir.path());
    assert_eq!(result.keys().collect::<Vec<_>>(), ["proj-\u{fffd}"]);
    assert_eq!(result["proj-\u{fffd}"], [memory.join("a.md")]);
}

#[cfg(unix)]
#[test]
fn scan_projects_skips_symlinked_project_dir() {
    let dir = tempfile::tempdir().unwrap();
    write_memory(dir.path(), "real-proj", &[("a.md", "a")]);
    let projects = dir.path().join("projects");
    std::os::unix::fs::symlink(projects.join("real-proj"), projects.join("linked")).unwrap();

    let result = scan_projects(dir.path());
    assert_eq!(result.keys().collect::<Vec<_>>(), ["real-proj"]);
}
