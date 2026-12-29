// codechi:test rit
use super::*;
use crate::test_support::InstallTreeHomeOverride;

fn create_plaintext(value: &str) -> Result<(), String> {
    let (result, resolver_calls) = create_trapped(value, true);
    assert_eq!(resolver_calls, 0, "the backup resolver never runs for a plaintext create");
    result
}

fn register_after_create(value: &str) -> Result<(), String> {
    create_plaintext(value)?;
    register(value)
}

#[test]
fn create_and_register_refuse_inside_the_install_tree_and_go_through_outside_it() {
    let rows: [(&str, fn(&str) -> Result<(), String>, &str, bool, Option<&str>); 4] = [
        ("create inside", create_plaintext, "home/.mootx01/estates/work", true, None),
        ("register inside", register, "home/.mootx01/estates/work", true, None),
        ("create outside", create_plaintext, "work", false, Some("databases/work")),
        ("register outside", register_after_create, "estates/work", true, Some("estates/work")),
    ];
    let mut failures = Vec::new();
    for (name, command, value, by_path, registered_at) in rows {
        let s = configuration("inside-tree");
        let home = s.dir.join("home");
        std::fs::create_dir_all(&home).unwrap();
        let _home = InstallTreeHomeOverride::set(&home);
        let value = if by_path { s.dir.join(value).display().to_string() } else { value.to_string() };
        let expected = match registered_at {
            Some(_) => Ok(()),
            None => Err(format!(
                "refused: {}/.mootx01/estates/work is inside {}/.mootx01, which uninstall removes; choose a path outside it",
                home.display(),
                home.display()
            )),
        };
        let result = command(&value);
        if result != expected {
            failures.push(format!("{name}: expected {expected:?}, got {result:?}"));
        }
        if std::fs::symlink_metadata(home.join(".mootx01")).is_ok() {
            failures.push(format!("{name}: something was written inside the tree"));
        }
        let registered = EstateCatalog::open().unwrap().record_named("work").map(|r| r.directory.clone());
        if registered != registered_at.map(|relative| s.dir.join(relative)) {
            failures.push(format!("{name}: registered {registered:?}"));
        }
        if backup_entries(&s) != 0 {
            failures.push(format!("{name}: a key backup was recorded"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
